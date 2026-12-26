//! `Strict-Transport-Security`: hosts that asked to be reached only by https.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use url::{Host, Url};

use crate::data;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Rule {
    /// Seconds since 1970.
    until: u64,
    subdomains: bool,
}

#[derive(Default)]
pub struct Hsts {
    hosts: Mutex<BTreeMap<String, Rule>>,
    file: Option<PathBuf>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs())
}

impl Hsts {
    pub fn new(persistent: bool) -> Self {
        let file = persistent.then(|| data::directory().join("hsts.json"));
        let hosts = file.as_ref().map(|f| data::read(f)).unwrap_or_default();
        Self { hosts: Mutex::new(hosts), file }
    }

    /// Remembers what a response from `url` says in the header.
    pub fn note(&self, url: &Url, header: &str) {
        // Plain http could be forged, and addresses have no names to protect.
        let (true, Some(Host::Domain(host))) = (matches!(url.scheme(), "https" | "wss"), url.host()) else { return };
        let (mut age, mut subdomains) = (None, false);
        for part in header.split(';') {
            let (name, value) = part.split_once('=').unwrap_or((part, ""));
            match name.trim().to_ascii_lowercase().as_str() {
                "max-age" => age = value.trim().trim_matches('"').parse::<u64>().ok(),
                "includesubdomains" => subdomains = true,
                _ => {}
            }
        }
        let Some(age) = age else { return };
        let mut hosts = self.hosts.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = if age == 0 {
            hosts.remove(host).is_some()
        } else {
            let rule = Rule { until: now().saturating_add(age), subdomains };
            // Not worth a write for a few seconds more.
            let old = hosts.insert(host.to_owned(), rule);
            old.is_none_or(|o| o.subdomains != subdomains || rule.until.abs_diff(o.until) > 3600)
        };
        if changed && let Some(file) = &self.file {
            data::write(file, &*hosts);
        }
    }

    pub fn applies(&self, host: &str) -> bool {
        let hosts = self.hosts.lock().unwrap_or_else(PoisonError::into_inner);
        let now = now();
        std::iter::successors(Some(host), |h| h.split_once('.').map(|p| p.1))
            .enumerate()
            .any(|(depth, h)| hosts.get(h).is_some_and(|r| r.until > now && (depth == 0 || r.subdomains)))
    }

    /// Turns `http` into `https` (and `ws` into `wss`) where the host asked.
    pub fn upgrade(&self, url: &mut Url) {
        if url.host_str().is_some_and(|h| self.applies(h)) {
            secure(url);
        }
    }
}

/// The encrypted form of an `http` or `ws` address.
pub fn secure(url: &mut Url) {
    let scheme = match url.scheme() {
        "http" => "https",
        "ws" => "wss",
        _ => return,
    };
    let _ = url.set_scheme(scheme);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_and_upgrades() {
        let hsts = Hsts::new(false);
        let url = |u| Url::parse(u).unwrap();
        hsts.note(&url("http://a.test/"), "max-age=100");
        assert!(!hsts.applies("a.test"));
        hsts.note(&url("https://a.test/"), "max-age=100; includeSubDomains");
        let mut plain = url("http://b.a.test/x?y");
        hsts.upgrade(&mut plain);
        assert_eq!(plain.as_str(), "https://b.a.test/x?y");
        hsts.note(&url("https://a.test/"), "max-age=0");
        assert!(!hsts.applies("a.test"));
    }
}
