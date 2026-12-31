//! The bytes behind `CompressionStream` and `DecompressionStream`.

use std::io::Read;

use flate2::read::{DeflateDecoder, DeflateEncoder, GzDecoder, GzEncoder, ZlibDecoder, ZlibEncoder};
use flate2::Compression;
use rquickjs::{Ctx, Exception, TypedArray};

/// A few compressed bytes can expand without end, so output stops here.
const LIMIT: u64 = 256 << 20;

fn run(format: &str, data: &[u8], decompress: bool) -> Option<Vec<u8>> {
    let level = Compression::default();
    let reader: Box<dyn Read + '_> = match (format, decompress) {
        ("gzip", false) => Box::new(GzEncoder::new(data, level)),
        ("deflate", false) => Box::new(ZlibEncoder::new(data, level)),
        ("deflate-raw", false) => Box::new(DeflateEncoder::new(data, level)),
        ("gzip", true) => Box::new(GzDecoder::new(data)),
        ("deflate", true) => Box::new(ZlibDecoder::new(data)),
        ("deflate-raw", true) => Box::new(DeflateDecoder::new(data)),
        _ => return None,
    };
    let mut out = Vec::new();
    reader.take(LIMIT + 1).read_to_end(&mut out).ok()?;
    (out.len() as u64 <= LIMIT).then_some(out)
}

pub fn native<'js>(ctx: Ctx<'js>, format: String, data: TypedArray<'js, u8>, decompress: bool) -> rquickjs::Result<TypedArray<'js, u8>> {
    // SAFETY: read before any script can touch the buffer again.
    let input = unsafe { data.as_bytes() }.unwrap_or_default();
    match run(&format, input, decompress) {
        Some(out) => TypedArray::new(ctx, out),
        None => Err(Exception::throw_type(&ctx, "the data could not be (de)compressed")),
    }
}
