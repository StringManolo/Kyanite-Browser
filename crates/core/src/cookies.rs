//! The cookie jar, open enough for the settings pages to list and delete.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use cookie_store::{CookieStore, RawCookie};
use cookie::SameSite;
use reqwest::header::HeaderValue;
use url::Url;

use crate::{data, site};

/// How a request relates to the page that makes it, for `SameSite`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Context {
    /// The page's own site, or the user's own doing.
    #[default]
    Same,
    /// The user following a link to another site.
    Visit,
    /// Another site asking for a resource, or sending a form.
    Cross,
}

/// Cookies that no server should be able to set.
fn acceptable(cookie: &RawCookie<'_>, url: &Url) -> bool {
    let secure = cookie.secure().unwrap_or(false);
    let https = url.scheme() == "https";
    let name = cookie.name();
    (!secure || https || site::is_local(url))
        && (cookie.same_site() != Some(SameSite::None) || secure)
        && (!name.starts_with("__Secure-") || secure && https)
        && (!name.starts_with("__Host-") || secure && https && cookie.domain().is_none() && cookie.path() == Some("/"))
}

/// Parses a cookie and applies the public suffix rule: nobody sets a cookie
/// for all of `com` or `github.io`.
fn parse(text: &str, url: &Url) -> Option<RawCookie<'static>> {
    let mut cookie = RawCookie::parse(text.to_owned()).ok()?;
    if let Some(domain) = cookie.domain().map(|d| d.trim_start_matches('.').to_ascii_lowercase())
        && site::is_public_suffix(&domain)
    {
        // Only the suffix itself may, and then just for itself.
        if url.host_str() != Some(domain.as_str()) {
            return None;
        }
        cookie.unset_domain();
    }
    acceptable(&cookie, url).then_some(cookie)
}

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
            let Some(cookie) = parse(text, url) else {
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

impl Jar {
    /// Keeps the `Set-Cookie` headers of a response.
    pub fn receive(&self, headers: &mut dyn Iterator<Item = &HeaderValue>, url: &Url, context: Context) {
        let mut state = self.state();
        if Self::refuses(&state, url) {
            return;
        }
        let cookies = headers
            .filter_map(|h| h.to_str().ok())
            .filter_map(|h| parse(h, url))
            // What another site's resources may not send, they may not set.
            .filter(|c| context != Context::Cross || c.same_site() == Some(SameSite::None));
        state.store.store_response_cookies(cookies, url);
    }

    /// The `Cookie` header of a request. A cookie that says nothing about
    /// `SameSite` counts as `Lax`, as in Chrome.
    pub fn header(&self, url: &Url, context: Context) -> Option<HeaderValue> {
        let state = self.state();
        if Self::refuses(&state, url) {
            return None;
        }
        let line = state
            .store
            .matches(url)
            .into_iter()
            .filter(|c| match context {
                Context::Same => true,
                Context::Visit => c.same_site() != Some(SameSite::Strict),
                Context::Cross => c.same_site() == Some(SameSite::None),
            })
            .map(|c| format!("{}={}", c.name(), c.value()))
            .collect::<Vec<_>>()
            .join("; ");
        if line.is_empty() { None } else { HeaderValue::from_str(&line).ok() }
    }
}

/// The jar as one kind of request sees it.
pub struct Seen {
    pub jar: std::sync::Arc<Jar>,
    pub context: Context,
}

impl reqwest::cookie::CookieStore for Seen {
    fn set_cookies(&self, headers: &mut dyn Iterator<Item = &HeaderValue>, url: &Url) {
        self.jar.receive(headers, url, self.context);
    }

    fn cookies(&self, url: &Url) -> Option<HeaderValue> {
        self.jar.header(url, self.context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_read_and_write_all_but_http_only() {
        let jar = Jar::new(false);
        let url = Url::parse("https://a.test/").unwrap();
        let header = HeaderValue::from_static("secret=1; Path=/; HttpOnly");
        jar.receive(&mut [&header].into_iter(), &url, Context::Same);
        jar.set_from_script(&url, "seen=yes; Max-Age=60");
        jar.set_from_script(&url, "secret=2; Path=/");
        assert_eq!(jar.for_script(&url), "seen=yes");
        assert!(jar.header(&url, Context::Same).unwrap().to_str().unwrap().contains("secret=1"));
        jar.set_from_script(&url, "seen=; Max-Age=0");
        assert_eq!(jar.for_script(&url), "");
    }

    #[test]
    fn cookies_can_be_listed_blocked_and_removed() {
        let jar = Jar::new(false);
        let url = Url::parse("https://a.test/").unwrap();
        let header = HeaderValue::from_static("id=1; Path=/");
        jar.receive(&mut [&header].into_iter(), &url, Context::Same);
        assert_eq!(jar.list().len(), 1);
        assert_eq!(jar.header(&url, Context::Same).unwrap(), "id=1");
        jar.allow(true, BTreeSet::from(["a.test".to_owned()]));
        assert!(jar.header(&url, Context::Same).is_none());
        jar.allow(true, BTreeSet::new());
        jar.remove(Some("a.test"), None);
        assert!(jar.list().is_empty());
    }

    fn set(jar: &Jar, url: &Url, context: Context, header: &str) {
        let header = HeaderValue::from_str(header).unwrap();
        jar.receive(&mut [&header].into_iter(), url, context);
    }

    #[test]
    fn same_site_decides_what_crosses() {
        let jar = Jar::new(false);
        let url = Url::parse("https://a.test/").unwrap();
        for header in ["s=1; SameSite=Strict", "l=1; SameSite=Lax", "d=1", "n=1; SameSite=None; Secure", "bad=1; SameSite=None"] {
            set(&jar, &url, Context::Same, header);
        }
        let sent = |context| {
            let line = jar.header(&url, context).map(|h| h.to_str().unwrap().to_owned()).unwrap_or_default();
            let mut names: Vec<&str> = line.split("; ").filter_map(|c| c.split_once('=').map(|p| p.0)).collect();
            names.sort_unstable();
            names.join(" ")
        };
        assert_eq!(sent(Context::Same), "d l n s");
        assert_eq!(sent(Context::Visit), "d l n");
        assert_eq!(sent(Context::Cross), "n");
        set(&jar, &url, Context::Cross, "x=1");
        assert_eq!(sent(Context::Same), "d l n s");
    }

    #[test]
    fn nobody_owns_a_public_suffix() {
        let jar = Jar::new(false);
        let url = Url::parse("https://evil.github.io/").unwrap();
        set(&jar, &url, Context::Same, "a=1; Domain=github.io");
        set(&jar, &url, Context::Same, "b=1; Domain=.io");
        set(&jar, &url, Context::Same, "__Host-c=1; Secure; Path=/; Domain=evil.github.io");
        assert!(jar.list().is_empty());
        set(&jar, &url, Context::Same, "d=1; Domain=evil.github.io");
        assert_eq!(jar.list().len(), 1);
    }
}
