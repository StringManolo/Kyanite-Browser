//! Kyanite core: everything that does not depend on the user interface.

pub mod config;
pub mod cookies;
pub mod csp;
pub mod data;
pub mod dump;
pub mod download;
pub mod hsts;
pub mod log;
pub mod net;
pub mod passwords;
pub mod replay;
pub mod rtc;
pub mod site;
pub mod socket;
pub mod storage;
pub mod tabs;
pub mod turn;

use url::Url;

/// Turns what the user typed into a URL (`example.com` means https).
pub fn parse_address(input: &str) -> Result<Url, url::ParseError> {
    let input = input.trim();
    if input.contains("://") {
        Url::parse(input)
    } else {
        Url::parse(&format!("https://{input}"))
    }
}

/// Text made safe to put inside HTML.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::parse_address;

    #[test]
    fn address_without_scheme_is_https() {
        assert_eq!(parse_address(" example.com ").unwrap().as_str(), "https://example.com/");
        assert_eq!(parse_address("http://a.test/x").unwrap().as_str(), "http://a.test/x");
    }
}
