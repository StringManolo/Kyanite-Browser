//! Kyanite core: everything that does not depend on the user interface.

use std::sync::Arc;

use blitz_dom::DocumentConfig;
use blitz_html::HtmlDocument;
use blitz_net::Provider;
use blitz_traits::net::{NetProvider, Request};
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

/// Downloads a page and builds its document. Sub-resources (CSS, images,
/// fonts) are fetched through `net` as the document asks for them.
pub async fn load(net: Arc<Provider>, url: Url) -> Result<HtmlDocument, String> {
    let (final_url, body) = net
        .fetch_async(Request::get(url))
        .await
        .map_err(|e| format!("{e:?}"))?;
    Ok(HtmlDocument::from_markup(
        &String::from_utf8_lossy(&body),
        DocumentConfig {
            base_url: Some(final_url),
            net_provider: Some(net as Arc<dyn NetProvider>),
            ..Default::default()
        },
    ))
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
