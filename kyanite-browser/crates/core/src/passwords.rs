//! Saved logins, encrypted with AES-256-GCM.
//!
//! The key is random and kept in a file next to them, which only keeps the
//! passwords from being read at a glance or from a copy of `passwords.json`
//! alone. With a master password the key is derived from it instead and is not
//! written anywhere.

use std::io::ErrorKind;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};

use crate::data::{directory, write, write_bytes};

const ROUNDS: u32 = 600_000;
const KEY_LEN: usize = 32;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Login {
    pub origin: String,
    pub user: String,
    pub password: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Contents {
    logins: Vec<Login>,
    /// Origins the user does not want to be asked about.
    never: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Sealed {
    /// Present when the key comes from a master password.
    salt: Option<String>,
    nonce: String,
    data: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum State {
    #[default]
    Open,
    /// Waits for the master password.
    Locked,
    /// The file or its key is damaged or missing. Nothing is written over it.
    Unreadable,
}

#[derive(Default)]
pub struct Passwords {
    dir: PathBuf,
    contents: Contents,
    state: State,
    /// Set while a master password protects the file.
    master: Option<(Vec<u8>, [u8; KEY_LEN])>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok()).collect()
}

fn random<const N: usize>() -> Option<[u8; N]> {
    let mut bytes = [0; N];
    SystemRandom::new().fill(&mut bytes).ok()?;
    Some(bytes)
}

fn derived(master: &str, salt: &[u8]) -> [u8; KEY_LEN] {
    let mut key = [0; KEY_LEN];
    let rounds = NonZeroU32::new(ROUNDS).unwrap_or(NonZeroU32::MIN);
    ring::pbkdf2::derive(ring::pbkdf2::PBKDF2_HMAC_SHA256, rounds, salt, master.as_bytes(), &mut key);
    key
}

fn cipher(key: &[u8]) -> Option<LessSafeKey> {
    Some(LessSafeKey::new(UnboundKey::new(&AES_256_GCM, key).ok()?))
}

fn open(sealed: &Sealed, key: &[u8]) -> Option<Contents> {
    let nonce = Nonce::try_assume_unique_for_key(&unhex(&sealed.nonce)?).ok()?;
    let mut data = unhex(&sealed.data)?;
    let plain = cipher(key)?.open_in_place(nonce, Aad::empty(), &mut data).ok()?;
    serde_json::from_slice(plain).ok()
}

impl Passwords {
    pub fn load() -> Self {
        Self::load_from(&directory())
    }

    fn file(&self) -> PathBuf {
        self.dir.join("passwords.json")
    }

    fn key_file(&self) -> PathBuf {
        self.dir.join("passwords.key")
    }

    fn sealed(&self) -> Option<Sealed> {
        serde_json::from_slice(&std::fs::read(self.file()).ok()?).ok()
    }

    pub fn load_from(dir: &Path) -> Self {
        let mut this = Self { dir: dir.to_owned(), ..Self::default() };
        let bytes = match std::fs::read(this.file()) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return this,
            Err(_) => {
                this.state = State::Unreadable;
                return this;
            }
        };
        if let Ok(sealed) = serde_json::from_slice::<Sealed>(&bytes) {
            if sealed.salt.is_some() {
                this.state = State::Locked;
            } else {
                let contents = std::fs::read(this.key_file()).ok().and_then(|key| open(&sealed, &key));
                match contents {
                    Some(contents) => this.contents = contents,
                    None => this.state = State::Unreadable,
                }
            }
        } else if let Ok(contents) = serde_json::from_slice(&bytes) {
            // Written in clear by version 0.5: encrypt it now.
            this.contents = contents;
            this.save();
        } else {
            this.state = State::Unreadable;
        }
        this
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn has_master(&self) -> bool {
        self.master.is_some() || self.state == State::Locked
    }

    pub fn unlock(&mut self, master: &str) -> bool {
        let Some(sealed) = self.sealed() else { return false };
        let Some(salt) = sealed.salt.as_deref().and_then(unhex) else { return false };
        let key = derived(master, &salt);
        let Some(contents) = open(&sealed, &key) else { return false };
        self.contents = contents;
        self.master = Some((salt, key));
        self.state = State::Open;
        true
    }

    /// Forgets the key until the master password is typed again.
    pub fn lock(&mut self) {
        if self.master.take().is_some() {
            self.contents = Contents::default();
            self.state = State::Locked;
        }
    }

    /// An empty password goes back to the key file.
    pub fn set_master(&mut self, master: &str) -> bool {
        if self.state != State::Open {
            return false;
        }
        if master.is_empty() {
            self.master = None;
        } else {
            let Some(salt) = random::<16>() else { return false };
            self.master = Some((salt.to_vec(), derived(master, &salt)));
            let _ = std::fs::remove_file(self.key_file());
        }
        self.save();
        true
    }

    /// Deletes everything, for a forgotten master password.
    pub fn reset(&mut self) {
        let _ = std::fs::remove_file(self.file());
        let _ = std::fs::remove_file(self.key_file());
        *self = Self { dir: std::mem::take(&mut self.dir), ..Self::default() };
    }

    fn key(&self) -> Option<[u8; KEY_LEN]> {
        if let Some((_, key)) = &self.master {
            return Some(*key);
        }
        if let Ok(key) = std::fs::read(self.key_file())
            && let Ok(key) = key.try_into()
        {
            return Some(key);
        }
        let key = random::<KEY_LEN>()?;
        write_bytes(&self.key_file(), &key).ok()?;
        Some(key)
    }

    pub fn save(&self) {
        // Nothing to keep and nothing kept before: leave no files.
        let empty = self.contents.logins.is_empty() && self.contents.never.is_empty();
        if self.state != State::Open || (empty && self.master.is_none() && !self.file().exists()) {
            return;
        }
        let sealed = (|| {
            let nonce = random::<NONCE_LEN>()?;
            let mut data = serde_json::to_vec(&self.contents).ok()?;
            cipher(&self.key()?)?
                .seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::empty(), &mut data)
                .ok()?;
            let salt = self.master.as_ref().map(|(salt, _)| hex(salt));
            Some(Sealed { salt, nonce: hex(&nonce), data: hex(&data) })
        })();
        match sealed {
            Some(sealed) => write(&self.file(), &sealed),
            None => crate::log::line("could not encrypt the passwords"),
        }
    }

    pub fn logins(&self) -> &[Login] {
        &self.contents.logins
    }

    pub fn never(&self) -> &[String] {
        &self.contents.never
    }

    /// The latest login saved for an origin.
    pub fn find(&self, origin: &str) -> Option<&Login> {
        self.contents.logins.iter().rev().find(|l| l.origin == origin)
    }

    pub fn worth_asking(&self, login: &Login) -> bool {
        self.state == State::Open && !self.contents.never.contains(&login.origin) && !self.contents.logins.contains(login)
    }

    pub fn keep(&mut self, login: Login) {
        self.contents.logins.retain(|l| l.origin != login.origin || l.user != login.user);
        self.contents.logins.push(login);
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.contents.logins.len() {
            self.contents.logins.remove(index);
        }
    }

    pub fn never_for(&mut self, origin: String) {
        self.contents.never.push(origin);
    }

    pub fn ask_again(&mut self, origin: &str) {
        self.contents.never.retain(|o| o != origin);
    }
}

#[cfg(test)]
mod tests {
    use super::{Login, Passwords, State};

    #[test]
    fn passwords_are_stored_encrypted() {
        let dir = std::env::temp_dir().join(format!("kyanite-passwords-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // What version 0.5 left in clear.
        std::fs::write(
            dir.join("passwords.json"),
            r#"{"logins":[{"origin":"https://a.test","user":"me","password":"hunter2"}],"never":[]}"#,
        )
        .unwrap();
        let login = Login { origin: "https://a.test".into(), user: "me".into(), password: "hunter2".into() };
        let on_disk = || std::fs::read_to_string(dir.join("passwords.json")).unwrap();

        let mut saved = Passwords::load_from(&dir);
        assert_eq!(saved.find("https://a.test"), Some(&login));
        assert!(!on_disk().contains("hunter2"));
        assert_eq!(Passwords::load_from(&dir).logins(), std::slice::from_ref(&login));

        assert!(saved.set_master("open sesame"));
        assert!(!dir.join("passwords.key").exists());
        let mut again = Passwords::load_from(&dir);
        assert_eq!(again.state(), State::Locked);
        assert!(again.logins().is_empty());
        again.save();
        assert!(!again.unlock("wrong"));
        assert!(again.unlock("open sesame"));
        assert_eq!(again.logins(), [login]);

        // A lost key never ends with the file overwritten.
        assert!(again.set_master(""));
        std::fs::remove_file(dir.join("passwords.key")).unwrap();
        let before = on_disk();
        let lost = Passwords::load_from(&dir);
        assert_eq!(lost.state(), State::Unreadable);
        lost.save();
        assert_eq!(on_disk(), before);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
