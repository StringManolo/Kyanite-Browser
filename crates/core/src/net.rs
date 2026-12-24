//! The one HTTP client: pages, sub-resources and downloads share cookies.
//! Only http, https and data URLs: web content can never read local files.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use blitz_traits::net::{Body, Bytes, EntryValue, NetHandler, NetProvider, NetWaker, Request};
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use url::Url;

use crate::{download, escape, log};

const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux) KyaniteBrowser/0.1";
/// Text bigger than this is saved instead of shown.
const MAX_SHOWN_TEXT: u64 = 4 * 1024 * 1024;

pub enum Fetched {
    Page { url: Url, html: String },
    Download { path: PathBuf, bytes: u64 },
}

pub struct Net {
    client: reqwest::Client,
    /// Without cookies, for what scripts ask of other sites.
    anonymous: reqwest::Client,
    waker: Arc<dyn NetWaker>,
    handle: tokio::runtime::Handle,
}

impl Net {
    /// Must be called inside a tokio runtime.
    pub fn new(waker: Arc<dyn NetWaker>) -> Result<Self, String> {
        // Fails only if a provider is already installed, which is fine.
        // rustls marks ring as deprecated for lacking post-quantum key exchange.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .cookie_store(true)
            .connect_timeout(Duration::from_secs(20))
            .read_timeout(Duration::from_secs(60))
            .build()
            .map_err(|e| e.to_string())?;
        let anonymous = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(20))
            .read_timeout(Duration::from_secs(60))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self { client, anonymous, waker, handle: tokio::runtime::Handle::current() })
    }

    async fn send(client: &reqwest::Client, request: Request) -> Result<reqwest::Response, String> {
        if !matches!(request.url.scheme(), "http" | "https") {
            return Err(format!("scheme not allowed: {}", request.url.scheme()));
        }
        let mut builder = client.request(request.method, request.url).headers(request.headers);
        if let Some(content_type) = &request.content_type {
            builder = builder.header(CONTENT_TYPE, content_type);
        }
        builder = match request.body {
            Body::Bytes(bytes) => builder.body(bytes),
            Body::Form(form) => {
                let pairs: Vec<(String, String)> = form
                    .0
                    .into_iter()
                    .filter_map(|e| match e.value {
                        EntryValue::String(v) => Some((e.name, v)),
                        _ => None,
                    })
                    .collect();
                builder.form(&pairs)
            }
            Body::Empty => builder,
        };
        builder.send().await.map_err(|e| e.to_string())
    }

    /// A sub-resource (style, image, font, script): the whole body in memory.
    pub async fn bytes(client: &reqwest::Client, request: Request) -> Result<(Url, Bytes), String> {
        if request.url.scheme() == "data" {
            let data = data_url::DataUrl::process(request.url.as_str()).map_err(|_| "invalid data: URL")?;
            let (body, _) = data.decode_to_vec().map_err(|_| "invalid data: URL")?;
            return Ok((request.url, body.into()));
        }
        let response = Self::send(client, request).await?;
        if !response.status().is_success() {
            return Err(format!("HTTP {}", response.status()));
        }
        let url = response.url().clone();
        Ok((url, response.bytes().await.map_err(|e| e.to_string())?))
    }

    pub fn anonymous_client(&self) -> reqwest::Client {
        self.anonymous.clone()
    }

    pub fn client(&self) -> reqwest::Client {
        self.client.clone()
    }

    /// A top level load: shows what a browser shows, saves everything else.
    pub async fn navigate(client: reqwest::Client, request: Request) -> Result<Fetched, String> {
        if request.url.scheme() == "data" {
            let (url, body) = Self::bytes(&client, request).await?;
            let html = String::from_utf8_lossy(&body).into_owned();
            return Ok(Fetched::Page { url, html });
        }
        let response = Self::send(&client, request).await?;
        let url = response.url().clone();
        let header = |name| response.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_owned);
        let disposition = header(CONTENT_DISPOSITION);
        let mime = header(CONTENT_TYPE)
            .map(|v| v.split(';').next().unwrap_or("").trim().to_ascii_lowercase())
            .unwrap_or_default();
        let attachment = disposition.as_deref().is_some_and(|d| d.trim_start().starts_with("attachment"));
        let small = response.content_length().is_none_or(|n| n <= MAX_SHOWN_TEXT);

        if !attachment {
            if matches!(mime.as_str(), "" | "text/html" | "application/xhtml+xml") {
                let html = response.text().await.map_err(|e| e.to_string())?;
                return Ok(Fetched::Page { url, html });
            }
            if mime.starts_with("image/") {
                let html = format!("<title>Image</title><img src=\"{}\">", escape(url.as_str()));
                return Ok(Fetched::Page { url, html });
            }
            let textual = mime.starts_with("text/")
                || matches!(mime.as_str(), "application/json" | "application/xml" | "application/javascript");
            if textual && small {
                let text = response.text().await.map_err(|e| e.to_string())?;
                let html = format!("<title>Text</title><pre>{}</pre>", escape(&text));
                return Ok(Fetched::Page { url, html });
            }
        }
        if !response.status().is_success() {
            return Err(format!("HTTP {}", response.status()));
        }
        save(response, disposition.as_deref()).await
    }
}

/// What a script gets back from `fetch`.
#[derive(Debug, Default)]
pub struct ScriptResponse {
    /// 0 if there is no answer to give; `body` then says why.
    pub status: u16,
    pub body: String,
    pub headers: Vec<(String, String)>,
}

/// A request made by a script of a page at `origin`. With `cors` the address
/// is on another origin: no cookies go with it, and its server has to allow
/// the page to read the answer.
pub async fn script_request(
    client: reqwest::Client,
    origin: url::Origin,
    url: Url,
    method: &str,
    body: String,
    headers: &[(String, String)],
    cors: bool,
) -> ScriptResponse {
    let refused = |why: String| ScriptResponse { body: why, ..Default::default() };
    if url.scheme() == "data" {
        return match Net::bytes(&client, Request::get(url)).await {
            Ok((_, bytes)) => ScriptResponse {
                status: 200,
                body: String::from_utf8_lossy(&bytes).into_owned(),
                headers: Vec::new(),
            },
            Err(e) => refused(e),
        };
    }
    let mut request = client.request(method.parse().unwrap_or_default(), url).body(body);
    for (name, value) in headers {
        if !matches!(name.as_str(), "cookie" | "host" | "origin" | "referer" | "user-agent" | "content-length") {
            request = request.header(name, value);
        }
    }
    if cors {
        request = request.header("origin", origin.ascii_serialization());
    }
    let response = match request.send().await {
        Ok(response) => response,
        Err(e) => return refused(e.to_string()),
    };
    // A redirect may have left the origin even if the request did not start there.
    if !cors && response.url().origin() != origin {
        return refused("redirect to another origin".into());
    }
    if cors {
        let allowed = response.headers().get("access-control-allow-origin").and_then(|v| v.to_str().ok());
        if !allowed.is_some_and(|a| a == "*" || a == origin.ascii_serialization()) {
            return refused("the other site does not allow this page to read it (CORS)".into());
        }
    }
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .filter(|(name, _)| name.as_str() != "set-cookie")
        .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_owned())))
        .collect();
    ScriptResponse { status, body: response.text().await.unwrap_or_default(), headers }
}

/// Writes the body to disk as it arrives. A failed download leaves nothing.
async fn save(mut response: reqwest::Response, disposition: Option<&str>) -> Result<Fetched, String> {
    let name = download::file_name(disposition, response.url());
    let (path, mut file) =
        download::create_unique(&download::directory(), &name).map_err(|e| e.to_string())?;
    let mut bytes = 0;
    let result: Result<(), String> = async {
        while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
            file.write_all(&chunk).map_err(|e| e.to_string())?;
            bytes += chunk.len() as u64;
        }
        Ok(())
    }
    .await;
    if let Err(error) = result {
        let _ = std::fs::remove_file(&path);
        return Err(error);
    }
    Ok(Fetched::Download { path, bytes })
}

impl NetProvider for Net {
    fn fetch(&self, doc_id: usize, request: Request, handler: Box<dyn NetHandler>) {
        let (client, waker) = (self.client.clone(), self.waker.clone());
        self.handle.spawn(async move {
            let asked = request.url.to_string();
            log::line(&format!("resource {asked}"));
            match Net::bytes(&client, request).await {
                Ok((url, bytes)) => handler.bytes(url.to_string(), bytes),
                Err(error) => {
                    log::line(&format!("resource failed {asked}: {error}"));
                    handler.error(asked, error)
                }
            }
            waker.wake(doc_id);
        });
    }
}
