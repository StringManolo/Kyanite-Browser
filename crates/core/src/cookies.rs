//! The cookie jar, open enough for the settings pages to list and delete.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use cookie_store::{CookieStore, RawCookie};
use reqwest::header::HeaderValue;
use url::Url;

use crate::data;

#[derive(Default)]
struct State {
    store: CookieStore,
    accept: bool,
    /// Hosts whose cookies are neither kept nor sent.
    blocked: BTreeSet<String>,
}

pub struct Jar {
    state: Mutex<State>,
    /// `None` keeps everything in memory, for private tabs.
    file: Option<PathBuf>,
}

/// A cookie as the settings page shows it.
pub struct Entry {
    pub domain: String,
    pub path: String,
    pub name: String,
}

impl Jar {
    pub fn new(persistent: bool) -> Self {
        let file = persistent.then(|| data::directory().join("cookies.json"));
        let store = file
            .as_ref()
            .and_then(|f| std::fs::File::open(f).ok())
            .and_then(|f| cookie_store::serde::json::load(std::io::BufReader::new(f)).ok())
            .unwrap_or_default();
        let state = State { store, accept: true, blocked: BTreeSet::new() };
        Self { state: Mutex::new(state), file }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn allow(&self, accept: bool, blocked: BTreeSet<String>) {
        let mut state = self.state();
        state.accept = accept;
        state.blocked = blocked;
    }

    /// What `document.cookie` of a page shows.
    pub fn for_script(&self, url: &Url) -> String {
        let state = self.state();
        if Self::refuses(&state, url) {
            return String::new();
        }
        state
            .store
            .matches(url)
            .into_iter()
            .filter(|c| !c.http_only().unwrap_or(false))
            .map(|c| format!("{}={}", c.name(), c.value()))
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// `document.cookie = ...`: never one that is `HttpOnly`.
    pub fn set_from_script(&self, url: &Url, text: &str) {
        {
            let mut state = self.state();
            if Self::refuses(&state, url) {
                return;
            }
            let Ok(cookie) = RawCookie::parse(text.to_owned()) else {
                return;
            };
            let guarded =
                state.store.matches(url).iter().any(|c| c.name() == cookie.name() && c.http_only().unwrap_or(false));
            if guarded || cookie.http_only().unwrap_or(false) {
                return;
            }
            // Refused (another domain, say) is the same as ignored.
            let _ = state.store.insert_raw(&cookie, url);
        }
        self.save();
    }

    /// Writes the cookies that outlive the session.
    pub fn save(&self) {
        let Some(file) = &self.file else { return };
        let mut bytes = Vec::new();
        if cookie_store::serde::json::save(&self.state().store, &mut bytes).is_ok()
            && let Err(error) = data::write_bytes(file, &bytes)
        {
            crate::log::line(&format!("could not save cookies: {error}"));
        }
    }

    pub fn list(&self) -> Vec<Entry> {
        let state = self.state();
        let mut list: Vec<Entry> = state
            .store
            .iter_unexpired()
            .map(|c| Entry {
                domain: String::from(&c.domain),
                path: String::from(&c.path),
                name: c.name().to_owned(),
            })
            .collect();
        list.sort_by(|a, b| (&a.domain, &a.name).cmp(&(&b.domain, &b.name)));
        list
    }

    /// Deletes one cookie, all of a domain, or with neither all of them.
    pub fn remove(&self, domain: Option<&str>, name: Option<&str>) {
        let gone: Vec<Entry> = self
            .list()
            .into_iter()
            .filter(|c| domain.is_none_or(|d| c.domain == d) && name.is_none_or(|n| c.name == n))
            .collect();
        {
            let mut state = self.state();
            for c in gone {
                state.store.remove(&c.domain, &c.path, &c.name);
            }
        }
        self.save();
    }

    fn refuses(state: &State, url: &Url) -> bool {
        !state.accept || url.host_str().is_some_and(|h| state.blocked.contains(h))
    }
}

impl reqwest::cookie::CookieStore for Jar {
    fn set_cookies(&self, headers: &mut dyn Iterator<Item = &HeaderValue>, url: &Url) {
        let mut state = self.state();
        if Self::refuses(&state, url) {
            return;
        }
        let cookies = headers
            .filter_map(|h| h.to_str().ok())
            .filter_map(|h| RawCookie::parse(h.to_owned()).ok());
        state.store.store_response_cookies(cookies, url);
    }

    fn cookies(&self, url: &Url) -> Option<HeaderValue> {
        let state = self.state();
        if Self::refuses(&state, url) {
            return None;
        }
        let line = state
            .store
            .get_request_values(url)
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>()
            .join("; ");
        if line.is_empty() { None } else { HeaderValue::from_str(&line).ok() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::cookie::CookieStore as _;

    #[test]
    fn scripts_read_and_write_all_but_http_only() {
        let jar = Jar::new(false);
        let url = Url::parse("https://a.test/").unwrap();
        let header = HeaderValue::from_static("secret=1; Path=/; HttpOnly");
        jar.set_cookies(&mut [&header].into_iter(), &url);
        jar.set_from_script(&url, "seen=yes; Max-Age=60");
        jar.set_from_script(&url, "secret=2; Path=/");
        assert_eq!(jar.for_script(&url), "seen=yes");
        assert!(jar.cookies(&url).unwrap().to_str().unwrap().contains("secret=1"));
        jar.set_from_script(&url, "seen=; Max-Age=0");
        assert_eq!(jar.for_script(&url), "");
    }

    #[test]
    fn cookies_can_be_listed_blocked_and_removed() {
        let jar = Jar::new(false);
        let url = Url::parse("https://a.test/").unwrap();
        let header = HeaderValue::from_static("id=1; Path=/");
        jar.set_cookies(&mut [&header].into_iter(), &url);
        assert_eq!(jar.list().len(), 1);
        assert_eq!(jar.cookies(&url).unwrap(), "id=1");
        jar.allow(true, BTreeSet::from(["a.test".to_owned()]));
        assert!(jar.cookies(&url).is_none());
        jar.allow(true, BTreeSet::new());
        jar.remove(Some("a.test"), None);
        assert!(jar.list().is_empty());
    }
}
