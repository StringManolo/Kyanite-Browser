//! The one HTTP client: pages, sub-resources and downloads share cookies.
//! Only http, https and data URLs: web content can never read local files.

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use blitz_traits::net::{Body, Bytes, EntryValue, NetHandler, NetProvider, NetWaker, Request};
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use url::Url;

use crate::config::Config;
use crate::cookies::{Context, Jar, Seen};
use crate::csp::{Csp, Kind};
use crate::hsts::{self, Hsts};
use crate::{download, escape, log, site};
/// Text bigger than this is saved instead of shown.
const MAX_SHOWN_TEXT: u64 = 4 * 1024 * 1024;

pub enum Fetched {
    /// `csp` holds the `Content-Security-Policy` headers.
    Page { url: Url, html: String, csp: Vec<String> },
    Download { path: PathBuf, bytes: u64 },
}

pub struct Net {
    clients: RwLock<Clients>,
    jar: Arc<Jar>,
    hsts: Arc<Hsts>,
    waker: Arc<dyn NetWaker>,
    handle: tokio::runtime::Handle,
    /// Private: no addresses in the log.
    quiet: bool,
}

#[derive(Clone)]
struct Clients {
    client: reqwest::Client,
    visit: reqwest::Client,
    cross: reqwest::Client,
    /// Without cookies, for what scripts ask of other sites.
    anonymous: reqwest::Client,
}

#[cfg(target_os = "android")]
fn android_roots() -> Vec<reqwest::Certificate> {
    ["/apex/com.android.conscrypt/cacerts", "/system/etc/security/cacerts"]
        .iter()
        .find_map(|folder| std::fs::read_dir(folder).ok())
        .into_iter()
        .flatten()
        .filter_map(|entry| std::fs::read(entry.ok()?.path()).ok())
        .filter_map(|pem| reqwest::Certificate::from_pem(&pem).ok())
        .collect()
}

fn clients(config: &Config, jar: Arc<Jar>) -> Result<Clients, String> {
    let builder = || -> Result<reqwest::ClientBuilder, String> {
        let mut headers = reqwest::header::HeaderMap::new();
        let language = match config.get("ui.language") {
            "es" => "es-ES,es;q=0.9,en;q=0.8",
            _ => "en-US,en;q=0.9",
        };
        headers.insert(reqwest::header::ACCEPT_LANGUAGE, reqwest::header::HeaderValue::from_static(language));
        let mut builder = reqwest::Client::builder()
            .user_agent(config.user_agent())
            .default_headers(headers)
            .connect_timeout(Duration::from_secs(20))
            .read_timeout(Duration::from_secs(60));
        // The system's verifier needs Java glue; trust the device's roots directly.
        #[cfg(target_os = "android")]
        {
            builder = builder.tls_certs_only(android_roots());
        }
        if let Some(proxy) = config.proxy() {
            // "socks5h": names are resolved by the proxy, never here, where they would tell what is visited.
            let proxy = proxy.strip_prefix("socks5://").map(|rest| format!("socks5h://{rest}")).unwrap_or(proxy);
            let local = reqwest::NoProxy::from_string("localhost,127.0.0.1,::1");
            let proxy = reqwest::Proxy::all(proxy).map_err(|e| format!("proxy: {e}"))?;
            builder = builder.proxy(proxy.no_proxy(local));
        }
        Ok(builder)
    };
    let seeing = |context| -> Result<reqwest::Client, String> {
        let seen = Arc::new(Seen { jar: jar.clone(), context });
        builder()?.cookie_provider(seen).build().map_err(|e| e.to_string())
    };
    Ok(Clients {
        client: seeing(Context::Same)?,
        visit: seeing(Context::Visit)?,
        cross: seeing(Context::Cross)?,
        anonymous: builder()?.build().map_err(|e| e.to_string())?,
    })
}

impl Net {
    /// Must be called inside a tokio runtime. Without `persistent` cookies
    /// stay in memory, for private tabs.
    pub fn new(waker: Arc<dyn NetWaker>, config: &Config, persistent: bool) -> Result<Self, String> {
        // Fails only if a provider is already installed, which is fine.
        // rustls marks ring as deprecated for lacking post-quantum key exchange.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let jar = Arc::new(Jar::new(persistent));
        let built = match clients(config, jar.clone()) {
            Ok(built) => built,
            // A bad proxy or user agent must not keep the browser from opening.
            Err(error) => {
                if config.proxy().is_some() {
                    return Err(error);
                }
                log::line(&format!("network settings ignored: {error}"));
                clients(&Config::default(), jar.clone())?
            }
        };
        let hsts = Arc::new(Hsts::new(persistent));
        let net = Self { clients: RwLock::new(built), jar, hsts, waker, handle: tokio::runtime::Handle::current(), quiet: !persistent };
        net.allow_cookies(config);
        Ok(net)
    }

    fn allow_cookies(&self, config: &Config) {
        let blocked = config.sites.iter().filter(|s| s.1.no_cookies).map(|s| s.0.clone()).collect();
        self.jar.allow(config.on("privacy.cookies"), blocked);
    }

    /// Applies changed settings. On error the previous ones stay.
    pub fn configure(&self, config: &Config) -> Result<(), String> {
        self.allow_cookies(config);
        let built = clients(config, self.jar.clone())?;
        *self.clients.write().unwrap_or_else(PoisonError::into_inner) = built;
        Ok(())
    }

    pub fn jar(&self) -> &Jar {
        &self.jar
    }

    pub fn hsts(&self) -> &Arc<Hsts> {
        &self.hsts
    }

    async fn send(client: &reqwest::Client, request: Request) -> Result<reqwest::Response, String> {
        if !matches!(request.url.scheme(), "http" | "https") {
            return Err(format!("scheme not allowed: {}", request.url.scheme()));
        }
        let address = request.url.to_string();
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
        let mut span = kyanite_perf::span("net.headers", &address);
        let response = builder.send().await.map_err(|e| e.to_string());
        match &response {
            Ok(response) => {
                span.number("status", response.status().as_u16());
                span.text("version", &format!("{:?}", response.version()));
                // reqwest removes these headers when it decompresses.
                if let Some(size) = response.content_length() {
                    span.number("length", size);
                }
            }
            Err(error) => span.text("error", error),
        }
        response
    }

    /// A sub-resource (style, image, font, script): the whole body in memory.
    /// The body of a resource, with where it came from and its type.
    async fn resource(
        client: &reqwest::Client,
        mut request: Request,
        hsts: Option<&Hsts>,
    ) -> Result<(Url, String, Bytes), String> {
        if request.url.scheme() == "data" {
            let data = data_url::DataUrl::process(request.url.as_str()).map_err(|_| "invalid data: URL")?;
            let mime = data.mime_type().to_string();
            let (body, _) = data.decode_to_vec().map_err(|_| "invalid data: URL")?;
            return Ok((request.url, mime, body.into()));
        }
        if let Some(hsts) = hsts {
            hsts.upgrade(&mut request.url);
        }
        if crate::replay::active() {
            let (mime, body) = crate::replay::answer(&request.url)?;
            return Ok((request.url, mime.to_owned(), body.into()));
        }
        let response = Self::send(client, request).await?;
        if let Some(hsts) = hsts {
            note(hsts, &response);
        }
        if !response.status().is_success() {
            return Err(format!("HTTP {}", response.status()));
        }
        let url = response.url().clone();
        let mime = response.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default().to_owned();
        let mut span = kyanite_perf::span("net.body", url.as_str());
        let body = response.bytes().await.map_err(|e| e.to_string())?;
        span.number("bytes", body.len());
        span.text("type", &mime);
        drop(span);
        Ok((url, mime, body))
    }

    pub async fn bytes(client: &reqwest::Client, request: Request) -> Result<(Url, Bytes), String> {
        Self::resource(client, request, None).await.map(|(url, _, body)| (url, body))
    }

    pub fn anonymous_client(&self) -> reqwest::Client {
        self.clients.read().unwrap_or_else(PoisonError::into_inner).anonymous.clone()
    }

    pub fn client(&self) -> reqwest::Client {
        self.clients.read().unwrap_or_else(PoisonError::into_inner).client.clone()
    }

    fn client_in(&self, context: Context) -> reqwest::Client {
        let clients = self.clients.read().unwrap_or_else(PoisonError::into_inner);
        match context {
            Context::Same => clients.client.clone(),
            Context::Visit => clients.visit.clone(),
            Context::Cross => clients.cross.clone(),
        }
    }

    /// Where a page's resource really comes from, and the client that asks:
    /// secure pages do not load plain http, and `SameSite` cookies stay home.
    pub fn for_resource(&self, page: &Url, url: &mut Url) -> reqwest::Client {
        upgrade_from(page, url);
        self.hsts.upgrade(url);
        let web = |u: &Url| matches!(u.scheme(), "http" | "https" | "ws" | "wss");
        let cross = web(url) && !site::same(page, url);
        self.client_in(if cross { Context::Cross } else { Context::Same })
    }

    /// The same for loading a whole page: `from` is the page that asked for
    /// it, none when the user did.
    pub fn for_page(&self, from: Option<&Url>, request: &mut Request) -> reqwest::Client {
        self.hsts.upgrade(&mut request.url);
        let context = match from {
            Some(from) if !site::same(from, &request.url) => {
                if request.method == "GET" { Context::Visit } else { Context::Cross }
            }
            _ => Context::Same,
        };
        self.client_in(context)
    }

    /// What the document at `page` downloads its images, styles and fonts with.
    pub fn provider(self: &Arc<Self>, page: Url, csp: Arc<RwLock<Csp>>) -> Arc<dyn NetProvider> {
        Arc::new(PageNet { net: self.clone(), page, csp })
    }

    /// A top level load: shows what a browser shows, saves everything else.
    pub async fn navigate(client: reqwest::Client, request: Request, hsts: &Hsts) -> Result<Fetched, String> {
        if request.url.scheme() == "data" {
            let (url, body) = Self::bytes(&client, request).await?;
            let html = String::from_utf8_lossy(&body).into_owned();
            return Ok(Fetched::Page { url, html, csp: Vec::new() });
        }
        if crate::replay::active() {
            let (_, body) = crate::replay::answer(&request.url)?;
            let html = String::from_utf8_lossy(&body).into_owned();
            return Ok(Fetched::Page { url: request.url, html, csp: Vec::new() });
        }
        let fragment = request.url.fragment().map(str::to_owned);
        let response = Self::send(&client, request).await?;
        note(hsts, &response);
        let csp: Vec<String> = response
            .headers()
            .get_all("content-security-policy")
            .iter()
            .filter_map(|v| v.to_str().ok().map(str::to_owned))
            .collect();
        let mut url = response.url().clone();
        if url.fragment().is_none() {
            url.set_fragment(fragment.as_deref());
        }
        let header = |name| response.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_owned);
        let disposition = header(CONTENT_DISPOSITION);
        let mime = header(CONTENT_TYPE)
            .map(|v| v.split(';').next().unwrap_or("").trim().to_ascii_lowercase())
            .unwrap_or_default();
        let attachment = disposition.as_deref().is_some_and(|d| d.trim_start().starts_with("attachment"));
        let small = response.content_length().is_none_or(|n| n <= MAX_SHOWN_TEXT);

        if !attachment {
            if matches!(mime.as_str(), "" | "text/html" | "application/xhtml+xml") {
                let mut span = kyanite_perf::span("net.body", url.as_str());
                let html = response.text().await.map_err(|e| e.to_string())?;
                span.number("bytes", html.len());
                span.text("type", "text/html");
                return Ok(Fetched::Page { url, html, csp });
            }
            if mime.starts_with("image/") {
                let html = format!("<title>Image</title><img src=\"{}\">", escape(url.as_str()));
                return Ok(Fetched::Page { url, html, csp });
            }
            let textual = mime.starts_with("text/")
                || matches!(mime.as_str(), "application/json" | "application/xml" | "application/javascript");
            if textual && small {
                let text = response.text().await.map_err(|e| e.to_string())?;
                let html = format!("<title>Text</title><pre>{}</pre>", escape(&text));
                return Ok(Fetched::Page { url, html, csp });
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
    pub body: Vec<u8>,
    pub headers: Vec<(String, String)>,
}

/// A request made by a script of a page at `origin`. With `cors` the address
/// is on another origin: no cookies go with it, and its server has to allow
/// the page to read the answer.
#[allow(clippy::too_many_arguments)]
pub async fn script_request(
    client: reqwest::Client,
    hsts: Arc<Hsts>,
    origin: url::Origin,
    mut url: Url,
    method: &str,
    body: Vec<u8>,
    headers: &[(String, String)],
    cors: bool,
) -> ScriptResponse {
    let refused = |why: String| ScriptResponse { body: why.into_bytes(), ..Default::default() };
    if url.scheme() == "data" {
        let mime = data_url::DataUrl::process(url.as_str()).map(|d| d.mime_type().to_string());
        return match Net::bytes(&client, Request::get(url)).await {
            Ok((_, bytes)) => ScriptResponse {
                status: 200,
                body: bytes.into(),
                headers: mime.map(|m| vec![("content-type".to_owned(), m)]).unwrap_or_default(),
            },
            Err(e) => refused(e),
        };
    }
    hsts.upgrade(&mut url);
    if crate::replay::active() {
        return match crate::replay::answer(&url) {
            Ok((mime, body)) => {
                ScriptResponse { status: 200, body, headers: vec![("content-type".to_owned(), mime.to_owned())] }
            }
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
    let upgraded = |u: &Url| {
        u.scheme() == "https" && origin.ascii_serialization().strip_prefix("http://").is_some_and(|rest| {
            u.origin().ascii_serialization().strip_prefix("https://") == Some(rest)
        })
    };
    if !cors && response.url().origin() != origin && !upgraded(response.url()) {
        return refused("redirect to another origin".into());
    }
    if cors {
        let allowed = response.headers().get("access-control-allow-origin").and_then(|v| v.to_str().ok());
        if !allowed.is_some_and(|a| a == "*" || a == origin.ascii_serialization()) {
            return refused("the other site does not allow this page to read it (CORS)".into());
        }
    }
    note(&hsts, &response);
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .filter(|(name, _)| name.as_str() != "set-cookie")
        .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_owned())))
        .collect();
    ScriptResponse { status, body: response.bytes().await.map(Into::into).unwrap_or_default(), headers }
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

/// Secure pages only load secure things, except from this machine.
pub fn upgrade_from(page: &Url, url: &mut Url) {
    if page.scheme() == "https" && !site::is_local(url) {
        hsts::secure(url);
    }
}

fn note(hsts: &Hsts, response: &reqwest::Response) {
    if let Some(header) = response.headers().get("strict-transport-security").and_then(|v| v.to_str().ok()) {
        hsts.note(response.url(), header);
    }
}

/// What kind of resource the answer turned out to be, by its type.
fn kind(mime: &str) -> Option<Kind> {
    let mime = mime.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    match mime.split_once('/') {
        Some(("image", _)) => Some(Kind::Image),
        Some(("font", _)) => Some(Kind::Font),
        Some(("application", t)) if t.contains("font") => Some(Kind::Font),
        _ if mime == "text/css" => Some(Kind::Style),
        _ => None,
    }
}

struct PageNet {
    net: Arc<Net>,
    page: Url,
    csp: Arc<RwLock<Csp>>,
}

impl NetProvider for PageNet {
    fn fetch(&self, doc_id: usize, mut request: Request, handler: Box<dyn NetHandler>) {
        let client = self.net.for_resource(&self.page, &mut request.url);
        let (waker, quiet) = (self.net.waker.clone(), self.net.quiet);
        let (csp, hsts) = (self.csp.clone(), self.net.hsts.clone());
        // Not even asked for when the policy refuses every kind it could be.
        let hopeless = {
            let csp = csp.read().unwrap_or_else(PoisonError::into_inner);
            ![Kind::Image, Kind::Style, Kind::Font].iter().any(|k| csp.allows(*k, &request.url))
        };
        self.net.handle.spawn(async move {
            let asked = request.url.clone();
            if !quiet {
                log::line(&format!("resource {asked}"));
            }
            let answer = if hopeless {
                Err("blocked by the page's Content-Security-Policy".to_owned())
            } else {
                Net::resource(&client, request, Some(&hsts)).await
            };
            let loaded = answer.and_then(|(url, mime, bytes)| {
                let csp = csp.read().unwrap_or_else(PoisonError::into_inner);
                match kind(&mime) {
                    Some(kind) if !csp.allows(kind, &asked) || !csp.allows(kind, &url) => {
                        Err("blocked by the page's Content-Security-Policy".to_owned())
                    }
                    _ => Ok((url, bytes)),
                }
            });
            match loaded {
                Ok((url, bytes)) => {
                    if !quiet {
                        crate::dump::save("resource", url.as_str(), &bytes);
                    }
                    handler.bytes(url.to_string(), bytes)
                }
                Err(error) => {
                    if !quiet {
                        log::line(&format!("resource failed {asked}: {error}"));
                    }
                    handler.error(asked.into(), error)
                }
            }
            waker.wake(doc_id);
        });
    }
}
