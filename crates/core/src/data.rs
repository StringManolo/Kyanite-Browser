//! What the browser remembers, as JSON files in `~/.kyanite-browser/`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

const MAX_VISITS: usize = 2000;

/// The user's folder: `HOME`, or `USERPROFILE` on Windows.
pub fn home() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).unwrap_or_else(|| ".".into()).into()
}

pub fn directory() -> PathBuf {
    home().join(".kyanite-browser")
}

/// A missing or damaged file gives the empty value.
pub fn read<T: DeserializeOwned + Default>(path: &Path) -> T {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Creates a folder only its owner can enter. On Windows the profile's
/// permissions are inherited.
pub fn private_directory(dir: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

/// Makes a file that is about to be created readable by its owner only.
pub fn private(_options: &mut std::fs::OpenOptions) {
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(_options, 0o600);
}

/// Replaces the file whole, readable only by its owner.
pub fn write_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        private_directory(dir)?;
    }
    let new = path.with_extension("new");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    private(&mut options);
    let mut file = options.open(&new)?;
    file.write_all(bytes)?;
    std::fs::rename(new, path)
}

pub fn write<T: Serialize>(path: &Path, value: &T) {
    let result = serde_json::to_vec_pretty(value).map_err(std::io::Error::from).and_then(|b| write_bytes(path, &b));
    if let Err(error) = result {
        crate::log::line(&format!("could not save {}: {error}", path.display()));
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// `2026-12-24 13:42` in the local time zone.
#[allow(unsafe_code)]
pub fn local_time(seconds: u64) -> String {
    let time = seconds as libc::time_t;
    // SAFETY: localtime_r only writes into `parts`.
    let parts = unsafe {
        let mut parts: libc::tm = std::mem::zeroed();
        #[cfg(unix)]
        libc::localtime_r(&time, &mut parts);
        #[cfg(windows)]
        libc::localtime_s(&mut parts, &time);
        parts
    };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        parts.tm_year + 1900,
        parts.tm_mon + 1,
        parts.tm_mday,
        parts.tm_hour,
        parts.tm_min
    )
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Visit {
    pub url: String,
    pub title: String,
    pub time: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct History {
    /// Oldest first.
    pub visits: Vec<Visit>,
}

impl History {
    pub fn load() -> Self {
        read(&directory().join("history.json"))
    }

    pub fn save(&self) {
        write(&directory().join("history.json"), self);
    }

    pub fn add(&mut self, url: &str, title: &str) {
        // Reloads do not pile up.
        if self.visits.last().is_some_and(|v| v.url == url) {
            self.visits.pop();
        }
        self.visits.push(Visit { url: url.to_owned(), title: title.to_owned(), time: now() });
        let extra = self.visits.len().saturating_sub(MAX_VISITS);
        self.visits.drain(..extra);
    }

    /// Pages often name themselves after they load.
    pub fn retitle(&mut self, url: &str, title: &str) {
        if let Some(visit) = self.visits.iter_mut().rev().find(|v| v.url == url) {
            visit.title = title.to_owned();
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Download {
    pub path: PathBuf,
    pub url: String,
    pub bytes: u64,
    pub time: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Downloads {
    pub files: Vec<Download>,
}

impl Downloads {
    pub fn load() -> Self {
        read(&directory().join("downloads.json"))
    }

    pub fn save(&self) {
        write(&directory().join("downloads.json"), self);
    }

    pub fn add(&mut self, path: &Path, url: &str, bytes: u64) {
        self.files.push(Download { path: path.to_owned(), url: url.to_owned(), bytes, time: now() });
    }
}
