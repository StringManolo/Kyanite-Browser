//! Timings for the benchmarks: with `KYANITE_PERF=<file>` every measured step
//! is written at once as a JSON line. Without it, each call is one check.

use std::fs::File;
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

struct Log {
    file: Mutex<File>,
    start: Instant,
}

fn log() -> Option<&'static Log> {
    static LOG: OnceLock<Option<Log>> = OnceLock::new();
    LOG.get_or_init(|| {
        let path = std::env::var_os("KYANITE_PERF").filter(|p| !p.is_empty())?;
        Some(Log { file: Mutex::new(File::create(path).ok()?), start: Instant::now() })
    })
    .as_ref()
}

pub fn on() -> bool {
    log().is_some()
}

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars().take(300) {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn write(log: &Log, kind: &str, name: &str, start: Instant, ms: f64, fields: &str) {
    let t = start.saturating_duration_since(log.start).as_secs_f64() * 1000.0;
    let comma = if fields.is_empty() { "" } else { "," };
    let line = format!("{{\"k\":{},\"n\":{},\"t\":{t:.3},\"ms\":{ms:.3}{comma}{fields}}}\n", quote(kind), quote(name));
    if let Ok(mut file) = log.file.lock() {
        let _ = file.write_all(line.as_bytes());
    }
}

/// Something that happened, with more JSON members in `fields`.
pub fn event(kind: &str, name: &str, fields: &str) {
    if let Some(log) = log() {
        write(log, kind, name, Instant::now(), 0.0, fields);
    }
}

/// Measures from now until it is dropped.
#[must_use]
pub struct Span(Option<(&'static str, String, Instant, String)>);

pub fn span(kind: &'static str, name: &str) -> Span {
    Span(on().then(|| (kind, name.to_owned(), Instant::now(), String::new())))
}

impl Span {
    /// Adds a member to the line; `value` must be a number.
    pub fn number(&mut self, key: &str, value: impl std::fmt::Display) {
        self.field(key, &value.to_string());
    }

    pub fn text(&mut self, key: &str, value: &str) {
        let value = quote(value);
        self.field(key, &value);
    }

    fn field(&mut self, key: &str, json: &str) {
        if let Some((.., fields)) = &mut self.0 {
            if !fields.is_empty() {
                fields.push(',');
            }
            *fields += &format!("\"{key}\":{json}");
        }
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        if let (Some((kind, name, start, fields)), Some(log)) = (self.0.take(), log()) {
            write(log, kind, &name, start, start.elapsed().as_secs_f64() * 1000.0, &fields);
        }
    }
}
