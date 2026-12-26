//! The primitives behind `crypto` and `crypto.subtle`. Keys live as bytes on
//! the JavaScript side; these functions keep no state.

use std::num::NonZeroU32;

use p256::ecdsa::signature::hazmat::{PrehashSigner, PrehashVerifier};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use p256::elliptic_curve::sec1::ToEncodedPoint;
use p256::pkcs8::{DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey};
use p256::{PublicKey, SecretKey};
use aes_gcm::aead::consts::{U12, U16};
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::aes::{Aes128, Aes256};
use aes_gcm::AesGcm;
use ring::rand::{SecureRandom, SystemRandom};
use ring::{digest, hmac, pbkdf2};
use rquickjs::{Ctx, Exception, TypedArray};

fn digest_of(hash: &str) -> Option<&'static digest::Algorithm> {
    Some(match hash {
        "SHA-1" => &digest::SHA1_FOR_LEGACY_USE_ONLY,
        "SHA-256" => &digest::SHA256,
        "SHA-384" => &digest::SHA384,
        "SHA-512" => &digest::SHA512,
        _ => return None,
    })
}

fn hmac_of(hash: &str) -> Option<hmac::Algorithm> {
    Some(match hash {
        "SHA-1" => hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY,
        "SHA-256" => hmac::HMAC_SHA256,
        "SHA-384" => hmac::HMAC_SHA384,
        "SHA-512" => hmac::HMAC_SHA512,
        _ => return None,
    })
}

fn pbkdf2_of(hash: &str) -> Option<pbkdf2::Algorithm> {
    Some(match hash {
        "SHA-1" => pbkdf2::PBKDF2_HMAC_SHA1,
        "SHA-256" => pbkdf2::PBKDF2_HMAC_SHA256,
        "SHA-384" => pbkdf2::PBKDF2_HMAC_SHA384,
        "SHA-512" => pbkdf2::PBKDF2_HMAC_SHA512,
        _ => return None,
    })
}

fn random(length: usize) -> Option<Vec<u8>> {
    let mut bytes = vec![0; length];
    SystemRandom::new().fill(&mut bytes).ok()?;
    Some(bytes)
}

fn public_bytes(key: &PublicKey) -> Vec<u8> {
    key.to_encoded_point(false).as_bytes().to_vec()
}

/// AES-GCM with the 12 byte IV everyone recommends, or the 16 byte one that
/// some libraries use. ring only takes the first.
fn aes(key: &[u8], iv: &[u8], data: &[u8], aad: &[u8], encrypt: bool) -> Option<Vec<u8>> {
    match (key.len(), iv.len()) {
        (16, 12) => gcm::<AesGcm<Aes128, U12>>(key, iv, data, aad, encrypt),
        (32, 12) => gcm::<AesGcm<Aes256, U12>>(key, iv, data, aad, encrypt),
        (16, 16) => gcm::<AesGcm<Aes128, U16>>(key, iv, data, aad, encrypt),
        (32, 16) => gcm::<AesGcm<Aes256, U16>>(key, iv, data, aad, encrypt),
        _ => None,
    }
}

fn gcm<C: KeyInit + Aead>(key: &[u8], iv: &[u8], data: &[u8], aad: &[u8], encrypt: bool) -> Option<Vec<u8>> {
    let cipher = C::new_from_slice(key).ok()?;
    let nonce = iv.try_into().ok()?;
    let payload = Payload { msg: data, aad };
    if encrypt { cipher.encrypt(nonce, payload).ok() } else { cipher.decrypt(nonce, payload).ok() }
}

fn hkdf(hash: &str, secret: &[u8], salt: &[u8], info: &[u8], length: usize) -> Option<Vec<u8>> {
    let algorithm = hmac_of(hash)?;
    let extracted = hmac::sign(&hmac::Key::new(algorithm, salt), secret);
    let key = hmac::Key::new(algorithm, extracted.as_ref());
    let mut out = Vec::new();
    let mut block: Vec<u8> = Vec::new();
    for counter in 1..=255u8 {
        if out.len() >= length {
            break;
        }
        let input = [block.as_slice(), info, &[counter]].concat();
        block = hmac::sign(&key, &input).as_ref().to_vec();
        out.extend_from_slice(&block);
    }
    if out.len() < length {
        return None;
    }
    out.truncate(length);
    Some(out)
}

/// One operation. The meaning of `a` to `d` and `n` depends on it.
fn operate(op: &str, hash: &str, a: &[u8], b: &[u8], c: &[u8], d: &[u8], n: u32) -> Option<Vec<u8>> {
    Some(match op {
        "random" => random(n as usize)?,
        "digest" => digest::digest(digest_of(hash)?, a).as_ref().to_vec(),
        "hmac" => hmac::sign(&hmac::Key::new(hmac_of(hash)?, a), b).as_ref().to_vec(),
        "aes-encrypt" => aes(a, b, c, d, true)?,
        "aes-decrypt" => aes(a, b, c, d, false)?,
        // `c` is as long as what is wanted.
        "pbkdf2" => {
            let mut out = vec![0; c.len()];
            // A page must not be able to freeze the browser for minutes.
            let rounds = NonZeroU32::new(n).filter(|n| n.get() <= 5_000_000)?;
            pbkdf2::derive(pbkdf2_of(hash)?, rounds, b, a, &mut out);
            out
        }
        "hkdf" => hkdf(hash, a, b, d, c.len())?,
        // The private key followed by the public one.
        "ec-generate" => loop {
            if let Ok(key) = SecretKey::from_slice(&random(32)?) {
                break [key.to_bytes().to_vec(), public_bytes(&key.public_key())].concat();
            }
        },
        "ec-public" => public_bytes(&SecretKey::from_slice(a).ok()?.public_key()),
        "ec-point" => public_bytes(&PublicKey::from_sec1_bytes(a).ok()?),
        "ecdh" => {
            let private = SecretKey::from_slice(a).ok()?;
            let public = PublicKey::from_sec1_bytes(b).ok()?;
            let shared = p256::ecdh::diffie_hellman(private.to_nonzero_scalar(), public.as_affine());
            shared.raw_secret_bytes().to_vec()
        }
        "ecdsa-sign" => {
            let key = SigningKey::from_slice(a).ok()?;
            let prehash = digest::digest(digest_of(hash)?, b);
            let signature: Signature = key.sign_prehash(prehash.as_ref()).ok()?;
            signature.to_bytes().to_vec()
        }
        "ecdsa-verify" => {
            let key = VerifyingKey::from_sec1_bytes(a).ok()?;
            let prehash = digest::digest(digest_of(hash)?, b);
            let good = Signature::from_slice(c).is_ok_and(|s| key.verify_prehash(prehash.as_ref(), &s).is_ok());
            vec![good.into()]
        }
        "spki-export" => PublicKey::from_sec1_bytes(a).ok()?.to_public_key_der().ok()?.as_bytes().to_vec(),
        "spki-import" => public_bytes(&PublicKey::from_public_key_der(a).ok()?),
        "pkcs8-export" => SecretKey::from_slice(a).ok()?.to_pkcs8_der().ok()?.as_bytes().to_vec(),
        "pkcs8-import" => SecretKey::from_pkcs8_der(a).ok()?.to_bytes().to_vec(),
        _ => return None,
    })
}

/// `inputs` are `a` to `d` of `operate`; those left out are empty.
#[allow(unsafe_code)]
pub(crate) fn native<'js>(
    ctx: Ctx<'js>,
    op: String,
    hash: String,
    inputs: Vec<TypedArray<'js, u8>>,
    n: u32,
) -> rquickjs::Result<TypedArray<'js, u8>> {
    let mut parts: [Vec<u8>; 4] = Default::default();
    for (part, input) in parts.iter_mut().zip(&inputs) {
        // SAFETY: copied at once, with no script running in between.
        *part = unsafe { input.as_bytes() }.unwrap_or_default().to_vec();
    }
    let [a, b, c, d] = &parts;
    match operate(&op, &hash, a, b, c, d, n) {
        Some(out) => TypedArray::new(ctx, out),
        None => Err(Exception::throw_message(&ctx, &format!("crypto: {op} failed"))),
    }
}
