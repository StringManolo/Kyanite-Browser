//! How fast this machine packs and unpacks with the libraries behind
//! `Content-Encoding`.

use std::io::{Read, Write};
use std::time::Instant;

fn time(name: &str, bytes: usize, work: impl Fn() -> Vec<u8>) -> Vec<u8> {
    let start = Instant::now();
    let mut out = Vec::new();
    for _ in 0..5 {
        out = work();
    }
    let ms = start.elapsed().as_secs_f64() * 200.0;
    println!("{name:<18} {ms:8.1} ms  {:6.0} MB/s  result {} bytes", bytes as f64 / 1000.0 / ms, out.len());
    out
}

fn main() {
    let text: Vec<u8> = (0..60_000)
        .flat_map(|i| format!("<div class=\"row r{}\"><a href=\"/item/{i}\">Item {}</a></div>\n", i % 13, i * 7919 % 99991).into_bytes())
        .collect();
    let size = text.len();
    let gzip = time("gzip compress", size, || {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&text).unwrap();
        encoder.finish().unwrap()
    });
    time("gzip decompress", size, || {
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(gzip.as_slice()).read_to_end(&mut out).unwrap();
        out
    });
    let brotli = time("brotli compress", size, || {
        let mut out = Vec::new();
        brotli::CompressorWriter::new(&mut out, 4096, 5, 22).write_all(&text).unwrap();
        out
    });
    time("brotli decompress", size, || {
        let mut out = Vec::new();
        brotli::Decompressor::new(brotli.as_slice(), 4096).read_to_end(&mut out).unwrap();
        out
    });
}
