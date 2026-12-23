//! A log that survives crashes: every line is written at once to a file.
//! `KYANITE_LOG` sets the path (default `~/.kyanite-browser.log`).

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

static FILE: OnceLock<Option<File>> = OnceLock::new();

pub fn path() -> PathBuf {
    if let Some(path) = std::env::var_os("KYANITE_LOG") {
        return path.into();
    }
    PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| ".".into())).join(".kyanite-browser.log")
}

/// Empties the log, then records panics with their place and backtrace.
pub fn init() {
    let file = File::create(path())
        .and_then(|_| OpenOptions::new().append(true).open(path()))
        .ok();
    let _ = FILE.set(file);
    std::panic::set_hook(Box::new(|panic| {
        line(&format!("PANIC {panic}\n{}", std::backtrace::Backtrace::force_capture()));
    }));
}

pub fn line(text: &str) {
    eprintln!("{text}");
    if let Some(Some(mut file)) = FILE.get().map(Option::as_ref) {
        let _ = writeln!(file, "{text}");
    }
}
