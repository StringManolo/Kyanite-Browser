//! Which hosts belong to the same owner, by the public suffix list.

use url::{Host, Url};

/// `a.example.co.uk` and `b.example.co.uk` are `example.co.uk`; addresses and
/// bare suffixes stand for themselves.
pub fn of(host: &str) -> &str {
    if host.starts_with('[') || host.parse::<std::net::IpAddr>().is_ok() {
        return host;
    }
    psl::domain_str(host).unwrap_or(host)
}

/// A domain under which anybody can register, like `com` or `github.io`.
pub fn is_public_suffix(domain: &str) -> bool {
    psl::domain_str(domain).is_none()
}

/// Same scheme and same owner. `ws` and `wss` count as `http` and `https`.
pub fn same(a: &Url, b: &Url) -> bool {
    let scheme = |u: &Url| match u.scheme() {
        "ws" => "http".to_owned(),
        "wss" => "https".to_owned(),
        other => other.to_owned(),
    };
    scheme(a) == scheme(b)
        && match (a.host(), b.host()) {
            (Some(Host::Domain(a)), Some(Host::Domain(b))) => of(a) == of(b),
            (a, b) => a.is_some() && a == b,
        }
}

/// This machine, where plain `http` never leaves it.
pub fn is_local(url: &Url) -> bool {
    match url.host() {
        Some(Host::Domain(name)) => name == "localhost" || name.ends_with(".localhost"),
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owners() {
        assert_eq!(of("a.b.example.co.uk"), "example.co.uk");
        assert_eq!(of("127.0.0.1"), "127.0.0.1");
        assert!(is_public_suffix("com") && is_public_suffix("github.io") && !is_public_suffix("example.com"));
        let url = |u| Url::parse(u).unwrap();
        assert!(same(&url("https://a.x.test/"), &url("wss://x.test/s")));
        assert!(!same(&url("http://x.test/"), &url("https://x.test/")));
        assert!(!same(&url("https://a.github.io/"), &url("https://b.github.io/")));
    }
}
