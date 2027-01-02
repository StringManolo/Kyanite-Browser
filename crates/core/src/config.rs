//! Settings: a flat table of keys, like `about:config`, so that the settings
//! pages and the raw editor change the same values.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use url::Url;

use crate::data;

/// Every key with its default value. Booleans are "true" or "false".
pub const DEFAULTS: &[(&str, &str)] = &[
    ("ui.language", "en"),
    ("ui.theme", "dark"),
    ("page.font_size", "16"),
    ("search.engine", "DuckDuckGo"),
    ("startup.page", "https://example.com/"),
    ("privacy.history", "true"),
    ("privacy.cookies", "true"),
    ("privacy.offer_passwords", "true"),
    ("developer.enabled", "false"),
    ("developer.javascript", "true"),
    ("developer.resources", "true"),
    ("developer.csp", "true"),
    ("developer.user_agent", ""),
    ("developer.proxy", ""),
    ("developer.disabled_apis", ""),
];

/// Set by `--proxy-server`; never saved.
static PROXY: std::sync::OnceLock<String> = std::sync::OnceLock::new();

pub fn force_proxy(proxy: String) {
    let _ = PROXY.set(proxy);
}

// Sites are told this is Firefox, so that they send the page Firefox gets.
#[cfg(target_os = "windows")]
pub const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:162.0) Gecko/20100101 Firefox/162.0";
#[cfg(target_os = "android")]
pub const USER_AGENT: &str = "Mozilla/5.0 (Android 14; Mobile; rv:162.0) Gecko/162.0 Firefox/162.0";
#[cfg(not(any(target_os = "windows", target_os = "android")))]
pub const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:162.0) Gecko/20100101 Firefox/162.0";

/// `%s` is replaced by what was typed.
pub const ENGINES: &[(&str, &str)] = &[
    ("DuckDuckGo", "https://html.duckduckgo.com/html/?q=%s"),
    ("DuckDuckGo Lite", "https://lite.duckduckgo.com/lite/?q=%s"),
    ("Google", "https://www.google.com/search?q=%s"),
    ("Bing", "https://www.bing.com/search?q=%s"),
    ("Brave", "https://search.brave.com/search?q=%s"),
    ("Wikipedia", "https://en.wikipedia.org/w/index.php?search=%s"),
    ("GitHub", "https://github.com/search?q=%s"),
];

/// Browser features that developer mode can take away from scripts.
pub const APIS: &[&str] = &[
    "fetch",
    "XMLHttpRequest",
    "localStorage",
    "sessionStorage",
    "history",
    "crypto",
    "matchMedia",
    "IntersectionObserver",
    "MutationObserver",
    "customElements",
    "open",
    "setInterval",
    "RTCPeerConnection",
];

/// What one site is not allowed to do.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Site {
    pub no_javascript: bool,
    pub no_cookies: bool,
    pub no_resources: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Only what differs from the defaults.
    values: BTreeMap<String, String>,
    /// Search engines added by the user: name and URL with `%s`.
    pub engines: Vec<(String, String)>,
    pub sites: BTreeMap<String, Site>,
}

fn path() -> PathBuf {
    data::directory().join("settings.json")
}

impl Config {
    pub fn load() -> Self {
        data::read(&path())
    }

    pub fn save(&self) {
        data::write(&path(), self);
    }

    pub fn get(&self, key: &str) -> &str {
        self.values.get(key).map(String::as_str).unwrap_or_else(|| {
            DEFAULTS.iter().find(|d| d.0 == key).map(|d| d.1).unwrap_or("")
        })
    }

    pub fn on(&self, key: &str) -> bool {
        self.get(key) == "true"
    }

    /// A `developer.*` value, or its default while developer mode is off.
    pub fn developer(&self, key: &str) -> &str {
        if self.on("developer.enabled") {
            self.get(key)
        } else {
            DEFAULTS.iter().find(|d| d.0 == key).map(|d| d.1).unwrap_or("")
        }
    }

    /// The proxy in use: the one of the command line, else the one of the
    /// developer settings.
    pub fn proxy(&self) -> Option<String> {
        let proxy = PROXY.get().map(String::as_str).unwrap_or_else(|| self.developer("developer.proxy"));
        (!proxy.is_empty()).then(|| proxy.to_owned())
    }

    /// False if the key is unknown or the value does not fit it.
    pub fn set(&mut self, key: &str, value: &str) -> bool {
        let Some(&(key, default)) = DEFAULTS.iter().find(|d| d.0 == key) else { return false };
        let value = value.trim();
        let fits = match key {
            "ui.language" => matches!(value, "en" | "es"),
            "ui.theme" => matches!(value, "dark" | "light"),
            "page.font_size" => value.parse::<u32>().is_ok_and(|n| (8..=40).contains(&n)),
            _ if matches!(default, "true" | "false") => matches!(value, "true" | "false"),
            _ => true,
        };
        if fits {
            if value == default {
                self.values.remove(key);
            } else {
                self.values.insert(key.to_owned(), value.to_owned());
            }
        }
        fits
    }

    pub fn reset(&mut self, key: &str) {
        self.values.remove(key);
    }

    pub fn user_agent(&self) -> &str {
        match self.developer("developer.user_agent") {
            "" => USER_AGENT,
            custom => custom,
        }
    }

    pub fn disabled_apis(&self) -> BTreeSet<String> {
        self.developer("developer.disabled_apis")
            .split([',', ' '])
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect()
    }

    /// The built-in search engines and then the user's.
    pub fn all_engines(&self) -> impl Iterator<Item = (&str, &str)> {
        let own = self.engines.iter().map(|(n, u)| (n.as_str(), u.as_str()));
        ENGINES.iter().copied().chain(own)
    }

    /// Adds a search engine. The URL must be http(s) and contain `%s`.
    pub fn add_engine(&mut self, name: &str, template: &str) -> bool {
        let (name, template) = (name.trim(), template.trim());
        let web = template.starts_with("https://") || template.starts_with("http://");
        if name.is_empty() || !web || !template.contains("%s") || self.all_engines().any(|e| e.0 == name) {
            return false;
        }
        self.engines.push((name.to_owned(), template.to_owned()));
        true
    }

    pub fn site(&self, url: &Url) -> Site {
        url.host_str().and_then(|h| self.sites.get(h)).cloned().unwrap_or_default()
    }

    /// Turns what was typed in the address bar into an address or a search.
    pub fn omnibox(&self, typed: &str) -> Option<Url> {
        let typed = typed.trim();
        if typed.is_empty() {
            return None;
        }
        if typed == "about:config" {
            return Url::parse("kyanite://config").ok();
        }
        if typed.contains("://") || typed.starts_with("data:") {
            return Url::parse(typed).ok();
        }
        if looks_like_host(typed) {
            let local = typed.starts_with("localhost") || typed.starts_with("127.");
            let scheme = if local { "http" } else { "https" };
            if let Ok(url) = Url::parse(&format!("{scheme}://{typed}")) {
                return Some(url);
            }
        }
        let engine = self.get("search.engine");
        let template = self.all_engines().find(|e| e.0 == engine).map_or(ENGINES[0].1, |e| e.1);
        let query: String = url::form_urlencoded::byte_serialize(typed.as_bytes()).collect();
        Url::parse(&template.replace("%s", &query)).ok()
    }
}

/// `example.com`, `localhost:8000/x` or `10.0.0.1`, but not `what is 3.5`.
fn looks_like_host(typed: &str) -> bool {
    if typed.contains(char::is_whitespace) {
        return false;
    }
    let authority = typed.split(['/', '?', '#']).next().unwrap_or("");
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) if port.parse::<u16>().is_ok() => (host, true),
        _ => (authority, false),
    };
    if host == "localhost" || port || host.starts_with('[') {
        return true;
    }
    let Some((_, last)) = host.rsplit_once('.') else { return false };
    let address = host.parse::<std::net::Ipv4Addr>().is_ok();
    address || (last.len() >= 2 && last.chars().any(char::is_alphabetic))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_omnibox_tells_addresses_from_searches() {
        let config = Config::default();
        let to = |typed: &str| config.omnibox(typed).unwrap().to_string();
        assert_eq!(to("example.com"), "https://example.com/");
        assert_eq!(to("localhost:8000/a"), "http://localhost:8000/a");
        assert_eq!(to("10.0.0.1"), "https://10.0.0.1/");
        assert_eq!(to("about:config"), "kyanite://config");
        for search in ["rust", "what is 3.5", "3.5", "a b.com"] {
            assert!(to(search).starts_with("https://html.duckduckgo.com/html/?q="), "{search}");
        }
    }

    #[test]
    fn values_are_checked_and_developer_ones_need_the_mode() {
        let mut config = Config::default();
        assert!(!config.set("ui.theme", "pink"));
        assert!(!config.set("no.such.key", "1"));
        assert!(config.set("developer.user_agent", "x"));
        assert_eq!(config.user_agent(), USER_AGENT);
        assert!(config.set("developer.enabled", "true"));
        assert_eq!(config.user_agent(), "x");
        assert!(!config.add_engine("bad", "file:///%s"));
    }
}
