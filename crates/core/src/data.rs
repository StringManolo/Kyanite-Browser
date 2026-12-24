//! What the browser remembers, as JSON files in `~/.kyanite-browser/`.

use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

const MAX_VISITS: usize = 2000;

pub fn directory() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| ".".into())).join(".kyanite-browser")
}

/// A missing or damaged file gives the empty value.
pub fn read<T: DeserializeOwned + Default>(path: &Path) -> T {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Replaces the file whole, readable only by its owner.
pub fn write_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    }
    let new = path.with_extension("new");
    let mut file = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&new)?;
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
        libc::localtime_r(&time, &mut parts);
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Login {
    pub origin: String,
    pub user: String,
    pub password: String,
}

/// Saved as plain text, readable only by the owner of the file: there is no
/// system keyring to hold a key where this browser runs.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Passwords {
    pub logins: Vec<Login>,
    /// Origins the user does not want to be asked about.
    pub never: Vec<String>,
}

impl Passwords {
    pub fn load() -> Self {
        read(&directory().join("passwords.json"))
    }

    pub fn save(&self) {
        write(&directory().join("passwords.json"), self);
    }

    /// The latest login saved for an origin.
    pub fn find(&self, origin: &str) -> Option<&Login> {
        self.logins.iter().rev().find(|l| l.origin == origin)
    }

    pub fn worth_asking(&self, login: &Login) -> bool {
        !self.never.contains(&login.origin) && !self.logins.contains(login)
    }

    pub fn keep(&mut self, login: Login) {
        self.logins.retain(|l| l.origin != login.origin || l.user != login.user);
        self.logins.push(login);
    }
}
