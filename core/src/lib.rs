//! Kyanite core: everything that does not depend on the user interface.

pub mod tabs;

use std::sync::Arc;

use blitz_net::Provider;
use blitz_traits::net::Request;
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

/// Downloads a page. Returns the URL after redirects and its HTML.
pub async fn fetch(net: Arc<Provider>, request: Request) -> Result<(Url, String), String> {
    let (final_url, body) = net.fetch_async(request).await.map_err(|e| format!("{e:?}"))?;
    let url = Url::parse(&final_url).map_err(|e| e.to_string())?;
    Ok((url, String::from_utf8_lossy(&body).into_owned()))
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
