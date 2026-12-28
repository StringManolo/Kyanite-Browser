//! `Content-Security-Policy`: what a page lets itself load and run. Enforced:
//! scripts, inline handlers, `eval`, connections, workers, forms, and the
//! stylesheets, images and fonts it downloads. Inline styles are not.

use std::collections::BTreeMap;

use ring::digest;
use url::Url;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Script,
    Connect,
    Style,
    Image,
    Font,
    Worker,
    Form,
    Media,
}

type Directives = BTreeMap<String, Vec<String>>;

/// All the policies of a page; each one of them has to agree.
#[derive(Clone, Debug, Default)]
pub struct Csp {
    page: Option<Url>,
    policies: Vec<Directives>,
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, &b)| n | u32::from(b) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() { BASE64[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// Whether one of `sources` is the hash of `code`.
fn hashed(sources: &[String], code: &str) -> bool {
    [("'sha256-", &digest::SHA256), ("'sha384-", &digest::SHA384), ("'sha512-", &digest::SHA512)]
        .iter()
        .any(|(prefix, algorithm)| {
            let mut found = sources.iter().filter_map(|s| s.strip_prefix(prefix)?.strip_suffix('\'')).peekable();
            found.peek().is_some() && {
                let hash = base64(digest::digest(algorithm, code.as_bytes()).as_ref());
                found.any(|h| h.replace('-', "+").replace('_', "/") == hash)
            }
        })
}

fn has(sources: &[String], word: &str) -> bool {
    sources.iter().any(|s| s.eq_ignore_ascii_case(word))
}

fn has_prefix(sources: &[String], prefix: &str) -> bool {
    sources.iter().any(|s| s.starts_with(prefix))
}

/// `'unsafe-inline'` counts only when no nonce or hash asks for more.
fn inline_open(sources: &[String]) -> bool {
    has(sources, "'unsafe-inline'")
        && !has(sources, "'strict-dynamic'")
        && !has_prefix(sources, "'nonce-")
        && !has_prefix(sources, "'sha")
}

fn nonced(sources: &[String], nonce: Option<&str>) -> bool {
    nonce.filter(|n| !n.is_empty()).is_some_and(|n| {
        sources.iter().any(|s| s.strip_prefix("'nonce-").and_then(|s| s.strip_suffix('\'')) == Some(n))
    })
}

/// A scheme that `wanted` stands for: itself or its encrypted form.
fn scheme_fits(wanted: &str, scheme: &str) -> bool {
    wanted == scheme || matches!((wanted, scheme), ("http", "https") | ("ws", "wss" | "http" | "https") | ("wss", "https"))
}

impl Csp {
    pub fn new(page: &Url) -> Self {
        Self { page: Some(page.clone()), policies: Vec::new() }
    }

    /// Adds the value of a header, or of a `<meta http-equiv>`.
    pub fn add(&mut self, value: &str) {
        for policy in value.split(',') {
            let mut directives = Directives::new();
            for directive in policy.split(';') {
                let mut words = directive.split_ascii_whitespace();
                let Some(name) = words.next() else { continue };
                directives.entry(name.to_ascii_lowercase()).or_insert_with(|| words.map(str::to_owned).collect());
            }
            if !directives.is_empty() {
                self.policies.push(directives);
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.policies.is_empty()
    }

    /// The source lists that rule over `names`, the first that each policy has.
    fn lists<'a>(&'a self, names: &'a [&str]) -> impl Iterator<Item = &'a [String]> {
        self.policies.iter().filter_map(move |p| names.iter().find_map(|n| p.get(*n)).map(Vec::as_slice))
    }

    fn matches(&self, source: &str, url: &Url) -> bool {
        let Some(page) = &self.page else { return false };
        let scheme = url.scheme();
        let network = matches!(scheme, "http" | "https" | "ws" | "wss");
        if source == "*" {
            return network || scheme == page.scheme();
        }
        if source.eq_ignore_ascii_case("'self'") {
            return url.origin() == page.origin()
                || network
                    && url.host_str() == page.host_str()
                    && scheme_fits(if page.scheme() == "https" { "wss" } else { "ws" }, scheme)
                    && url.port() == page.port();
        }
        if source.starts_with('\'') {
            return false;
        }
        if let Some(only) = source.strip_suffix(':').filter(|s| !s.contains(['/', '.'])) {
            return scheme_fits(&only.to_ascii_lowercase(), scheme);
        }
        let (wanted, rest) = match source.split_once("://") {
            Some((wanted, rest)) => (Some(wanted.to_ascii_lowercase()), rest),
            None => (None, source),
        };
        let fits = match &wanted {
            Some(wanted) => scheme_fits(wanted, scheme),
            None => network && (page.scheme() != "https" || matches!(scheme, "https" | "wss")),
        };
        let (rest, path) = match rest.find('/') {
            Some(at) => rest.split_at(at),
            None => (rest, ""),
        };
        let (host, port) = match rest.rsplit_once(':') {
            Some((host, port)) if !port.ends_with(']') => (host, Some(port)),
            _ => (rest, None),
        };
        let Some(actual) = url.host_str() else { return false };
        let host = host.to_ascii_lowercase();
        let host_fits = host == "*"
            || match host.strip_prefix('*') {
                Some(suffix) => actual.ends_with(suffix),
                None => actual == host,
            };
        let port_fits = match port {
            Some("*") => true,
            Some(port) => port.parse().ok() == url.port_or_known_default(),
            None => url.port().is_none(),
        };
        let path_fits = match path {
            "" | "/" => true,
            folder if folder.ends_with('/') => url.path().starts_with(folder),
            file => url.path() == file,
        };
        fits && host_fits && port_fits && path_fits
    }

    fn listed(&self, sources: &[String], url: &Url) -> bool {
        sources.iter().any(|s| self.matches(s, url))
    }

    /// Whether the page may load or talk to `url`.
    pub fn allows(&self, kind: Kind, url: &Url) -> bool {
        let names: &[&str] = match kind {
            Kind::Script => &["script-src-elem", "script-src", "default-src"],
            Kind::Connect => &["connect-src", "default-src"],
            Kind::Style => &["style-src-elem", "style-src", "default-src"],
            Kind::Image => &["img-src", "default-src"],
            Kind::Font => &["font-src", "default-src"],
            Kind::Worker => &["worker-src", "child-src", "script-src", "default-src"],
            Kind::Form => &["form-action"],
            Kind::Media => &["media-src", "default-src"],
        };
        // `'strict-dynamic'` lets trusted scripts start their workers.
        self.lists(names).all(|sources| {
            kind == Kind::Worker && has(sources, "'strict-dynamic'") || self.listed(sources, url)
        })
    }

    /// A `<script src>`. `written` is true for those in the page as it came,
    /// false for the ones that scripts add.
    pub fn allows_script(&self, url: &Url, nonce: Option<&str>, written: bool) -> bool {
        self.lists(&["script-src-elem", "script-src", "default-src"]).all(|sources| {
            if nonced(sources, nonce) {
                true
            } else if has(sources, "'strict-dynamic'") {
                !written
            } else {
                self.listed(sources, url)
            }
        })
    }

    /// An `import`: already trusted code asking for more.
    pub fn allows_import(&self, url: &Url) -> bool {
        self.lists(&["script-src-elem", "script-src", "default-src"])
            .all(|sources| has(sources, "'strict-dynamic'") || self.listed(sources, url))
    }

    /// The code written inside a `<script>`.
    pub fn allows_inline(&self, nonce: Option<&str>, code: &str) -> bool {
        self.lists(&["script-src-elem", "script-src", "default-src"])
            .all(|sources| inline_open(sources) || nonced(sources, nonce) || hashed(sources, code))
    }

    /// An attribute like `onclick`.
    pub fn allows_handler(&self, code: &str) -> bool {
        self.lists(&["script-src-attr", "script-src", "default-src"])
            .all(|sources| inline_open(sources) || has(sources, "'unsafe-hashes'") && hashed(sources, code))
    }

    pub fn allows_eval(&self) -> bool {
        self.lists(&["script-src", "default-src"]).all(|sources| has(sources, "'unsafe-eval'"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn csp(policy: &str) -> Csp {
        let mut csp = Csp::new(&Url::parse("https://a.test/dir/page").unwrap());
        csp.add(policy);
        csp
    }

    fn url(u: &str) -> Url {
        Url::parse(u).unwrap()
    }

    #[test]
    fn sources() {
        let c = csp("default-src 'self'; connect-src 'self' wss: https://api.test/v1/; img-src *.cdn.test data:");
        assert!(c.allows(Kind::Script, &url("https://a.test/x.js")));
        assert!(!c.allows(Kind::Script, &url("https://b.test/x.js")));
        assert!(!c.allows(Kind::Script, &url("http://a.test/x.js")));
        assert!(c.allows(Kind::Connect, &url("wss://any.test/")));
        assert!(c.allows(Kind::Connect, &url("https://api.test/v1/x")));
        // `wss:` also stands for https, so only plain http shows the path rule.
        assert!(!c.allows(Kind::Connect, &url("http://api.test/v2")));
        assert!(c.allows(Kind::Image, &url("https://i.cdn.test/a.png")));
        assert!(c.allows(Kind::Image, &url("data:image/png;base64,AA==")));
        assert!(!c.allows(Kind::Image, &url("https://cdn.test/a.png")));
        assert!(!c.allows_inline(None, "x()") && !c.allows_handler("x()") && !c.allows_eval());
        assert!(c.allows(Kind::Form, &url("https://b.test/")));
    }

    #[test]
    fn nonces_hashes_and_strict_dynamic() {
        // sha256 of "alert(1)"
        let c = csp("script-src 'nonce-abc' 'strict-dynamic' 'unsafe-inline' https: 'sha256-bhHHL3z2vDgxUt0W3dWQOrprscmda2Y5pLsLg4GF+pI='");
        let other = url("https://b.test/x.js");
        assert!(c.allows_inline(Some("abc"), "anything") && c.allows_inline(None, "alert(1)"));
        assert!(!c.allows_inline(None, "alert(2)") && !c.allows_inline(Some("no"), ""));
        assert!(c.allows_script(&other, Some("abc"), true) && !c.allows_script(&other, None, true));
        assert!(c.allows_script(&other, None, false) && c.allows_import(&other));
    }

    #[test]
    fn every_policy_has_to_agree() {
        let c = csp("script-src 'unsafe-inline' 'unsafe-eval', script-src 'self'");
        assert!(!c.allows_inline(None, "x") && !c.allows_eval());
        assert!(csp("img-src *").allows_inline(None, "x"));
    }
}
