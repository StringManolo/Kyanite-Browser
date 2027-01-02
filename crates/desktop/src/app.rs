//! Event loop: keeps the toolbar, the tabs and their documents in step.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, PoisonError, RwLock};
use std::time::{Duration, Instant};

use anyrender_vello_cpu::VelloCpuWindowRenderer;
use blitz_dom::{DocumentConfig, LocalName, NodeId, QualName, UserAgentStylesheet, ns};
use blitz_html::{HtmlDocument, HtmlProvider};
use blitz_shell::{
    BlitzApplication, BlitzShellEvent, BlitzShellProxy, View, WindowConfig,
    create_default_event_loop,
};
use blitz_traits::navigation::{NavigationOptions, NavigationProvider, NavigationTarget};
use blitz_traits::net::{Body, EntryValue, Request};
use style::values::specified::box_::DisplayInside;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use kyanite_core::config::Config;
use kyanite_core::data::{Downloads, History};
use kyanite_core::passwords::{Login, Passwords};
use kyanite_core::rtc::{self, Order};
use kyanite_core::socket::{self, Incoming, Outgoing};
use kyanite_core::storage::Sites;
use kyanite_core::csp::{Csp, Kind};
use kyanite_core::net::{Fetched, Net, ScriptResponse, script_request, upgrade_from};
use kyanite_core::tabs::{Tabs, Visit};
use kyanite_core::{dump, escape, log};
use kyanite_js::{
    Action, Area, Cookies, DialogKind, Engine, Options, PageDocument, SocketCommand, SocketEvent, Source, Storage,
    scripts,
};
use url::Url;

use crate::media::Players;
use kyanite_media::{Command, Player};
use winit_core::application::ApplicationHandler;
use winit_core::event::{ElementState, WindowEvent};
use winit_core::event_loop::{ActiveEventLoop, ControlFlow};
use winit_core::keyboard::{Key, ModifiersState, NamedKey};
use winit_core::window::{Theme, WindowId};

use crate::chrome::{self, Notice};
use crate::i18n::Lang;
use crate::pages;
use crate::scroll::Scrollbars;

fn disabled(variable: &str) -> bool {
    std::env::var_os(variable).is_some_and(|v| v == "1")
}

/// Links and forms of any document end up here, on the event loop.
struct Navigator(BlitzShellProxy);

impl NavigationProvider for Navigator {
    fn navigate_to(&self, options: NavigationOptions) {
        self.0.send_event(BlitzShellEvent::Navigate(Box::new(options)));
    }
}

struct Loaded {
    tab: u64,
    seq: u64,
    visit: Visit,
    url: Url,
    result: Result<Fetched, String>,
}

/// The sources of a page's scripts, in order, once all have arrived.
struct ScriptsReady {
    tab: u64,
    seq: u64,
    scripts: Vec<ScriptText>,
}

/// A script with its text.
struct ScriptText {
    node: NodeId,
    /// Empty for inline scripts.
    address: Option<String>,
    code: String,
    module: bool,
}

/// What a script's `fetch` asks for.
struct Ask {
    id: u32,
    url: Url,
    method: String,
    body: Vec<u8>,
    headers: Vec<(String, String)>,
}

/// How long an `import` may keep the window waiting.
const IMPORT_TIMEOUT: Duration = Duration::from_secs(20);

/// The answer to a script's `fetch`.
/// News of an `RTCPeerConnection` of a page.
struct PeerNews {
    tab: u64,
    seq: u64,
    id: u32,
    news: String,
    data: Vec<u8>,
}

/// News of a `WebSocket` of a page.
struct SocketNews {
    tab: u64,
    seq: u64,
    id: u32,
    event: Incoming,
}

struct Response {
    tab: u64,
    seq: u64,
    id: u32,
    answer: ScriptResponse,
}

/// Where the document of a tab lives.
struct Page {
    node: NodeId,
    doc_id: Option<usize>,
    /// Load that produced the document; replies for older ones are dropped.
    seq: u64,
    url: Option<Url>,
    /// What the page lets itself do.
    csp: Arc<Csp>,
    doc: Option<Rc<RefCell<blitz_dom::BaseDocument>>>,
    engine: Rc<RefCell<Option<Engine>>>,
    /// One of the browser's own pages, whose links are commands.
    internal: bool,
    /// Videos with `controls` clicked since the last look.
    media_clicks: Rc<RefCell<Vec<NodeId>>>,
}

/// Wakes the loop: a media file arrived or a player moved on.
struct MediaNews;

/// Text read from the clipboard, for the window that asked to paste.
#[cfg(all(unix, not(target_os = "android")))]
struct Pasted(winit_core::window::WindowId, String);

/// A page may write to the clipboard only this soon after a click or a key.
const ACTIVATION: std::time::Duration = std::time::Duration::from_secs(10);

struct App {
    inner: BlitzApplication<VelloCpuWindowRenderer>,
    runtime: tokio::runtime::Runtime,
    net: Arc<Net>,
    /// Exists while there are private tabs; its cookies are only in memory.
    private_net: Option<Arc<Net>>,
    waker: BlitzShellProxy,
    config: Config,
    history: History,
    downloads: Downloads,
    passwords: Passwords,
    /// `localStorage` and `indexedDB`; the second only for private tabs.
    sites: Sites,
    private_sites: Sites,
    /// `sessionStorage`, by tab and origin.
    sessions: HashMap<(u64, String), Area>,
    /// Open `WebSocket`s by tab, page and the number scripts gave them.
    sockets: HashMap<(u64, u64, u32), UnboundedSender<Outgoing>>,
    /// Open `RTCPeerConnection`s, the same way.
    peers: HashMap<(u64, u64, u32), UnboundedSender<Order>>,
    /// Waits for the user to say whether to save it.
    login: Option<Login>,
    reveal: Option<usize>,
    navigator: Arc<Navigator>,
    tabs: Tabs,
    pages: HashMap<u64, Page>,
    modifiers: ModifiersState,
    /// `--app`: one page in a window of its own, without tabs, bar or history.
    app_mode: bool,
    /// The last click or key press.
    used: Option<std::time::Instant>,
    drawn: bool,
    start: Option<String>,
    /// Shown in the toolbar until the next load.
    notice: Option<String>,
    scrollbars: Scrollbars,
    /// The page last told of its scroll position, and that position.
    scrolled: (u64, f64, f64),
    /// The window changed size and pages have yet to hear of it.
    resized: bool,
    told_videos: std::collections::HashSet<(u64, String)>,
    #[cfg(target_os = "android")]
    keyboard_shown: bool,
    players: Players,
}

impl App {
    fn view(&mut self) -> Option<&mut View<VelloCpuWindowRenderer>> {
        self.inner.windows.values_mut().next()
    }

    fn chrome_id(&mut self) -> Option<usize> {
        self.view().map(|v| v.doc.id())
    }

    fn lang(&self) -> Lang {
        Lang::new(self.config.get("ui.language"))
    }

    fn is_private(&mut self, tab: u64) -> bool {
        self.tabs.get_mut(tab).is_some_and(|t| t.private)
    }

    /// The network of a tab: private tabs have their own.
    fn net_of(&mut self, tab: u64) -> Arc<Net> {
        if !self.is_private(tab) {
            return self.net.clone();
        }
        if self.private_net.is_none() {
            match Net::new(Arc::new(self.waker.clone()), &self.config, false) {
                Ok(net) => self.private_net = Some(Arc::new(net)),
                Err(error) => log::line(&format!("no private network: {error}")),
            }
        }
        self.private_net.clone().unwrap_or_else(|| self.net.clone())
    }

    fn new_private_tab(&mut self) -> u64 {
        let id = self.new_tab();
        if let Some(tab) = self.tabs.get_mut(id) {
            tab.private = true;
        }
        id
    }

    fn new_tab(&mut self) -> u64 {
        let id = self.tabs.open();
        if let Some(view) = self.view() {
            let mut doc = view.doc.inner_mut();
            if let Ok(Some(pages)) = doc.query_selector("#pages") {
                let mut mutator = doc.mutate();
                let name = QualName::new(None, ns!(html), LocalName::from("div"));
                let node = mutator.create_element(name, Vec::new());
                mutator.set_attribute(node, QualName::new(None, ns!(), LocalName::from("class")), "page");
                mutator.append_children(pages, &[node]);
                drop(mutator);
                drop(doc);
                let page =
                    Page { node, doc_id: None, seq: 0, url: None, csp: Arc::default(), doc: None, engine: Rc::default(), internal: false, media_clicks: Rc::default() };
                self.pages.insert(id, page);
            }
        }
        id
    }

    fn close_tab(&mut self, id: u64) {
        self.tabs.close(id);
        if let Some(page) = self.pages.remove(&id)
            && let Some(view) = self.view()
        {
            let mut doc = view.doc.inner_mut();
            doc.remove_sub_document(page.node);
            doc.mutate().remove_and_drop_node(page.node);
        }
        self.sessions.retain(|(tab, _), _| *tab != id);
        if !self.tabs.iter().any(|t| t.private) {
            self.private_net = None;
            self.private_sites = Sites::in_memory();
        }
        if self.tabs.active().is_none() {
            self.new_tab();
        }
    }

    /// Redraws the toolbar and shows only the active page.
    fn refresh(&mut self) {
        let notice = match (&self.login, &self.notice) {
            (Some(login), _) => Some(Notice::SavePassword(&login.origin)),
            (None, Some(text)) => Some(Notice::Text(text)),
            _ => None,
        };
        let html = if self.app_mode { String::new() } else { chrome::toolbar(&self.tabs, notice, self.lang()) };
        let light = self.config.get("ui.theme") == "light";
        let active = self.tabs.active().map(|t| (t.id, t.title.clone()));
        let nodes: Vec<(u64, NodeId)> = self.pages.iter().map(|(id, p)| (*id, p.node)).collect();
        let app_mode = self.app_mode;
        let Some(view) = self.view() else { return };
        view.set_theme_override(Some(if light { Theme::Light } else { Theme::Dark }));
        {
            let mut doc = view.doc.inner_mut();
            if let Ok(Some(body)) = doc.query_selector("body") {
                let class = QualName::new(None, ns!(), LocalName::from("class"));
                doc.mutate().set_attribute(body, class, if light { "light" } else { "dark" });
            }
            if let Ok(Some(bar)) = doc.query_selector("#bar") {
                doc.mutate().set_inner_html(bar, &html);
            }
            for (id, node) in nodes {
                let show = active.as_ref().is_some_and(|a| a.0 == id);
                doc.set_style_property(node, "display", if show { "block" } else { "none" });
            }
        }
        if let Some((_, title)) = active {
            let name = if app_mode { title } else { format!("{title} - Kyanite Browser") };
            view.window.set_title(&name);
        }
        view.poll();
        view.request_redraw();
    }

    /// Loads what the user asked for.
    fn load(&mut self, tab: u64, request: Request, visit: Visit) {
        self.load_from(tab, request, visit, None);
    }

    /// Loads an address; `from` is the page that asked for it.
    fn load_from(&mut self, tab: u64, mut request: Request, visit: Visit, from: Option<Url>) {
        let internal = request.url.scheme() == "kyanite";
        let net = self.net_of(tab);
        let Some(state) = self.tabs.get_mut(tab) else { return };
        let seq = state.start();
        let private = state.private;
        self.notice = None;
        self.login = None;
        self.reveal = None;
        if internal {
            if state.commit(seq, request.url.clone(), visit) {
                self.show_internal(tab, seq, request.url, false);
            }
            return;
        }
        if !private {
            let mut shown = request.url.clone();
            shown.set_fragment(None);
            log::line(&format!("loading {shown}"));
        }
        let client = net.for_page(from.as_ref(), &mut request);
        kyanite_perf::event("nav", request.url.as_str(), "");
        let (proxy, url) = (self.inner.proxy.clone(), request.url.clone());
        self.runtime.spawn(async move {
            let result = Net::navigate(client, request, net.hsts()).await;
            let loaded = Loaded { tab, seq, visit, url, result };
            proxy.send_event(BlitzShellEvent::Embedder(Arc::new(loaded)));
        });
        self.refresh();
    }

    /// Draws one of the browser's own pages in a tab.
    fn show_internal(&mut self, tab: u64, seq: u64, url: Url, dialog: bool) {
        let html = pages::render(
            &url,
            &pages::Data {
                config: &self.config,
                history: &self.history,
                downloads: &self.downloads,
                passwords: &self.passwords,
                cookies: self.net.jar().list(),
                reveal: self.reveal,
                dialog,
            },
        );
        let title = pages::title(self.lang(), &url);
        let Some(view) = self.inner.windows.values_mut().next() else { return };
        let Some(page) = self.pages.get_mut(&tab) else { return };
        let shell_provider = view.doc.inner().shell_provider.clone();
        let document = HtmlDocument::from_markup(
            &html,
            DocumentConfig {
                base_url: Some(chrome::BASE.into()),
                navigation_provider: Some(self.navigator.clone()),
                html_parser_provider: Some(Arc::new(HtmlProvider)),
                shell_provider: Some(shell_provider),
                ..Default::default()
            },
        )
        .into_inner();
        page.doc_id = Some(document.id());
        page.seq = seq;
        page.url = Some(url);
        page.engine = Rc::default();
        page.csp = Arc::default();
        page.internal = true;
        let document = Rc::new(RefCell::new(document));
        page.doc = Some(document.clone());
        let wrapper = PageDocument { doc: document, engine: page.engine.clone(), media_clicks: page.media_clicks.clone() };
        view.doc.inner_mut().set_sub_document(page.node, Box::new(wrapper));
        if let Some(state) = self.tabs.get_mut(tab) {
            state.title = title.to_owned();
        }
        self.refresh();
    }

    fn send<T: Send + Sync + 'static>(proxy: &BlitzShellProxy, value: T) {
        proxy.send_event(BlitzShellEvent::Embedder(Arc::new(value)));
    }

    fn finish(&mut self, loaded: &Loaded) {
        let (url, html, csp) = match &loaded.result {
            Ok(Fetched::Page { url, html, csp }) => (url.clone(), html.clone(), csp.clone()),
            Ok(Fetched::Download { path, bytes }) => return self.downloaded(loaded, path, *bytes),
            Err(error) => (
                loaded.url.clone(),
                format!(
                    "<title>Error</title><h1>{}</h1><p>{}<p><code>{}</code>",
                    self.lang().t("This page could not be loaded", "No se pudo cargar la página"),
                    escape(loaded.url.as_str()),
                    escape(error)
                ),
                Vec::new(),
            ),
        };
        let Some(state) = self.tabs.get_mut(loaded.tab) else { return };
        if !state.commit(loaded.seq, url.clone(), loaded.visit) {
            return;
        }
        self.show(loaded.tab, loaded.seq, url, &html, &csp);
        self.net.jar().save();
        if loaded.result.is_ok() {
            self.remember(loaded.tab);
        }
    }

    /// Adds what a tab shows to the history, unless it must not be.
    fn remember(&mut self, tab: u64) {
        // The address of an app may carry a secret, such as the token of kyanite-onion.
        if self.app_mode {
            return;
        }
        let keep = self.config.on("privacy.history");
        let Some(state) = self.tabs.get_mut(tab) else { return };
        if let Some(url) = state.url().cloned()
            && keep
            && !state.private
            && matches!(url.scheme(), "http" | "https")
        {
            let title = state.title.clone();
            self.history.add(url.as_str(), &title);
            self.history.save();
        }
    }

    /// The tab keeps its page; only the notice is new.
    fn downloaded(&mut self, loaded: &Loaded, path: &std::path::Path, bytes: u64) {
        let Some(state) = self.tabs.get_mut(loaded.tab) else { return };
        if !state.cancel(loaded.seq) {
            return;
        }
        let empty = state.url().is_none();
        if !state.private {
            self.downloads.add(path, loaded.url.as_str(), bytes);
            self.downloads.save();
        }
        let lang = self.lang();
        let label = lang.t("Downloaded", "Descargado");
        let notice = format!("{label}: {} ({} KiB)", path.display(), bytes.div_ceil(1024));
        let Some(state) = self.tabs.get_mut(loaded.tab) else { return };
        if empty {
            state.title = lang.t("Download", "Descarga").into();
            let html = format!("<title>Download</title><p>{}", escape(&notice));
            self.show(loaded.tab, loaded.seq, loaded.url.clone(), &html, &[]);
        } else {
            self.notice = Some(notice);
            self.refresh();
        }
    }

    /// Builds the document of a tab and starts its scripts.
    fn show(&mut self, tab: u64, seq: u64, url: Url, html: &str, headers: &[String]) {
        let net = self.net_of(tab);
        let private = self.is_private(tab);
        let site = self.config.site(&url);
        let resources = !site.no_resources
            && self.config.developer("developer.resources") == "true"
            && !disabled("KYANITE_NO_RESOURCES");
        let run_scripts = !site.no_javascript
            && self.config.developer("developer.javascript") == "true"
            && !disabled("KYANITE_NO_JS");
        let font_size = self.config.get("page.font_size").to_owned();
        let enforce = self.config.developer("developer.csp") == "true";
        let mut policy = Csp::new(&url);
        if enforce {
            headers.iter().for_each(|h| policy.add(h));
        }
        // Resources start downloading while the page is parsed; `<meta>`
        // policies join before their answers are looked at.
        let shared = Arc::new(RwLock::new(policy.clone()));
        let Some(view) = self.inner.windows.values_mut().next() else { return };
        let Some(page) = self.pages.get_mut(&tab) else { return };

        let shell_provider = view.doc.inner().shell_provider.clone();
        if !private {
            log::line(&format!("parsing {} bytes from {url}", html.len()));
        }
        let mut parse = kyanite_perf::span("parse", url.as_str());
        parse.number("bytes", html.len());
        let mut document = HtmlDocument::from_markup(
            html,
            DocumentConfig {
                base_url: Some(url.to_string()),
                // Also off with KYANITE_NO_RESOURCES=1.
                net_provider: resources.then(|| net.provider(url.clone(), shared.clone())),
                navigation_provider: Some(self.navigator.clone()),
                html_parser_provider: Some(Arc::new(HtmlProvider)),
                shell_provider: Some(shell_provider),
                ..Default::default()
            },
        )
        .into_inner();
        drop(parse);
        if font_size != "16" {
            document.add_user_agent_stylesheet(UserAgentStylesheet::parse(&format!(":root{{font-size:{font_size}px}}")));
        }
        if !private {
            dump::save("page", url.as_str(), html.as_bytes());
        }
        // With scripts on, `<noscript>` has nothing to say (nor styles to apply).
        if run_scripts {
            for node in document.query_selector_all("noscript").unwrap_or_default() {
                document.mutate().remove_and_drop_all_children(node);
            }
        }
        if enforce {
            for node in document.query_selector_all("meta[http-equiv]").unwrap_or_default() {
                let Some(element) = document.get_node(node).and_then(|n| n.element_data()) else { continue };
                let attr = |n: &str| element.attrs().iter().find(|a| *a.name.local == *n).map(|a| a.value.to_string());
                if attr("http-equiv").is_some_and(|v| v.eq_ignore_ascii_case("content-security-policy"))
                    && let Some(content) = attr("content")
                {
                    policy.add(&content);
                }
            }
        }
        *shared.write().unwrap_or_else(PoisonError::into_inner) = policy.clone();
        let mut found = scripts(&document, &url);
        found.retain(|script| {
            let nonce = script.nonce.as_deref();
            let (allowed, what) = match &script.source {
                Source::Inline(code) => (policy.allows_inline(nonce, code), "an inline script"),
                Source::External(address) => (policy.allows_script(address, nonce, true), address.as_str()),
            };
            if !allowed && !private {
                log::line(&format!("[js error] Content-Security-Policy blocks {what}"));
            }
            allowed
        });
        let title = document
            .find_title_node()
            .map(|n| n.text_content().trim().to_owned())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| url.host_str().unwrap_or("Page").to_owned());
        page.doc_id = Some(document.id());
        page.seq = seq;
        page.url = Some(url.clone());
        page.csp = Arc::new(policy);
        page.engine = Rc::default();
        page.internal = false;
        let document = Rc::new(RefCell::new(document));
        page.doc = Some(document.clone());
        let wrapper = PageDocument { doc: document, engine: page.engine.clone(), media_clicks: page.media_clicks.clone() };
        view.doc.inner_mut().set_sub_document(page.node, Box::new(wrapper));
        if let Some(state) = self.tabs.get_mut(tab) {
            state.title = title;
        }
        if !private {
            self.fill_password(tab);
        }
        self.refresh();
        if !private {
            log::line("document shown");
        }
        kyanite_perf::event("shown", url.as_str(), "");

        // Also off with KYANITE_NO_JS=1.
        if !found.is_empty() && run_scripts {
            // Until js.done, a benchmark must not take silence for the end.
            kyanite_perf::event("js.begin", url.as_str(), "");
            let (net, proxy) = (net.clone(), self.inner.proxy.clone());
            self.runtime.spawn(async move {
                // All at once, then run in document order.
                let tasks: Vec<_> = found
                    .into_iter()
                    .map(|script| {
                        let (net, page) = (net.clone(), url.clone());
                        tokio::spawn(async move {
                            let (address, code) = match script.source {
                                Source::Inline(code) => (None, code),
                                Source::External(mut url) => {
                                    let address = url.to_string();
                                    let client = net.for_resource(&page, &mut url);
                                    let body = Net::bytes(&client, Request::get(url))
                                        .await
                                        .map_err(|e| log::line(&format!("[js error] {address}: {e}")))
                                        .ok()?;
                                    (Some(address), String::from_utf8_lossy(&body.1).into_owned())
                                }
                            };
                            Some(ScriptText { node: script.node, address, code, module: script.module })
                        })
                    })
                    .collect();
                let mut scripts = Vec::new();
                for task in tasks {
                    scripts.extend(task.await.ok().flatten());
                }
                Self::send(&proxy, ScriptsReady { tab, seq, scripts });
            });
        }
    }

    fn run_scripts(&mut self, ready: &ScriptsReady) {
        let net = self.net_of(ready.tab);
        let Some(page) = self.pages.get(&ready.tab).filter(|p| p.seq == ready.seq) else { return };
        let (Some(doc), Some(url)) = (page.doc.clone(), page.url.clone()) else { return };
        let (cell, csp) = (page.engine.clone(), page.csp.clone());
        let storage = self.storage_of(ready.tab, &url);
        let engine = match Engine::new(doc, &url) {
            Ok(engine) => engine,
            Err(error) => return log::line(&format!("[js error] could not start: {error}")),
        };
        engine.configure(&Options {
            user_agent: self.config.user_agent().to_owned(),
            language: self.lang().tag().to_owned(),
            disabled: self.disabled_apis(),
        });
        engine.set_storage(storage);
        engine.set_policy(csp);
        let (jar, at) = (net.clone(), url.clone());
        let (also, there) = (net.clone(), url.clone());
        engine.set_cookies(Cookies {
            read: Box::new(move || jar.jar().for_script(&at)),
            write: Box::new(move |text| also.jar().set_from_script(&there, text)),
        });
        let (site, lang) = (url.host_str().unwrap_or("").to_owned(), self.lang());
        // A page that keeps asking cannot hold the browser for ever.
        let left = std::cell::Cell::new(10u8);
        engine.set_dialogs(Rc::new(move |kind: DialogKind, message: &str, value: &str| {
            left.set(left.get().checked_sub(1)?);
            crate::dialog::ask(kind, &site, message, value, lang)
        }));
        // For `import` and for scripts added while running.
        let (from, at, handle) = (net.clone(), url.clone(), self.runtime.handle().clone());
        let private = self.tabs.get_mut(ready.tab).is_some_and(|t| t.private);
        engine.set_fetch(Arc::new(move |url: &Url| {
            log::line(&format!("import {url}"));
            let mut address = url.clone();
            let client = from.for_resource(&at, &mut address);
            let request = Net::bytes(&client, Request::get(address));
            let (_, body) = handle.block_on(async { tokio::time::timeout(IMPORT_TIMEOUT, request).await })
                .map_err(|_| "timed out".to_owned())??;
            if !private {
                dump::save("import", url.as_str(), &body);
            }
            Ok(String::from_utf8_lossy(&body).into_owned())
        }));
        for script in &ready.scripts {
            if let Some(address) = &script.address {
                engine.provide(address, &script.code);
            }
        }
        for (i, script) in ready.scripts.iter().enumerate() {
            let kind = if script.module { "module" } else { "script" };
            // Private tabs leave no addresses in the log, and nothing on disk.
            let from = script.address.as_deref().filter(|a| !private && !a.starts_with("data:")).unwrap_or("");
            log::line(&format!("{kind} {}/{} ({} bytes) {from}", i + 1, ready.scripts.len(), script.code.len()));
            let address = script.address.clone().unwrap_or_else(|| format!("{url}#inline-{i}"));
            if !private {
                dump::save("script", &address, script.code.as_bytes());
            }
            let mut span = kyanite_perf::span("js.script", &address);
            span.number("bytes", script.code.len());
            if script.module {
                engine.run_module(&address, &script.code);
            } else {
                engine.run_element(Some(script.node), url.as_str(), &script.code);
            }
        }
        engine.loaded();
        kyanite_perf::event("js.done", url.as_str(), "");
        // What the scripts left, to compare with what arrived.
        if !private && let Some(page) = self.pages.get(&ready.tab).and_then(|p| p.doc.as_ref()) {
            let document = page.borrow();
            dump::save("dom", url.as_str(), document.root_element().outer_html().as_bytes());
        }
        *cell.borrow_mut() = Some(engine);
        self.after_scripts();
    }

    /// What the scripts of a page find in their storage.
    fn storage_of(&mut self, tab: u64, url: &Url) -> Storage {
        let origin = url.origin();
        // Pages without an origin of their own keep nothing.
        if !origin.is_tuple() {
            return Storage::default();
        }
        let origin = origin.ascii_serialization();
        let private = self.is_private(tab);
        let sites = if private { &mut self.private_sites } else { &mut self.sites };
        let (local, databases) = sites.areas(&origin);
        let session = self.sessions.entry((tab, origin)).or_default().clone();
        Storage { local, session, databases }
    }

    fn respond(&mut self, response: &Response) {
        let Some(page) = self.pages.get(&response.tab).filter(|p| p.seq == response.seq) else { return };
        if let Some(engine) = page.engine.borrow().as_ref() {
            let answer = &response.answer;
            engine.respond(response.id, answer.status, &answer.body, &answer.headers);
        }
        self.after_scripts();
        self.net.jar().save();
    }

    fn fetch_for_script(&mut self, tab: u64, seq: u64, mut ask: Ask) {
        let Some(found) = self.pages.get(&tab) else { return };
        let (Some(page), csp) = (found.url.clone(), found.csp.clone()) else { return };
        upgrade_from(&page, &mut ask.url);
        let proxy = self.inner.proxy.clone();
        if !csp.allows(Kind::Connect, &ask.url) {
            let why = "blocked by the page's Content-Security-Policy";
            let answer = ScriptResponse { body: why.into(), ..Default::default() };
            return Self::send(&proxy, Response { tab, seq, id: ask.id, answer });
        }
        let net = self.net_of(tab);
        let cors = ask.url.scheme() != "data" && ask.url.origin() != page.origin();
        let client = if cors { net.anonymous_client() } else { net.client() };
        let asked = (!self.is_private(tab)).then(|| ask.url.to_string());
        let hsts = net.hsts().clone();
        self.runtime.spawn(async move {
            let answer =
                script_request(client, hsts, page.origin(), ask.url, &ask.method, ask.body, &ask.headers, cors).await;
            if let Some(asked) = asked {
                dump::save("fetch", &asked, &answer.body);
            }
            Self::send(&proxy, Response { tab, seq, id: ask.id, answer });
        });
    }

    /// What developer mode takes from scripts. WebRTC talks directly, around
    /// any proxy, so a proxy takes it away too.
    fn disabled_apis(&self) -> std::collections::BTreeSet<String> {
        let mut disabled = self.config.disabled_apis();
        if !self.config.developer("developer.proxy").is_empty() {
            disabled.insert("RTCPeerConnection".to_owned());
        }
        if disabled.contains("RTCPeerConnection") {
            disabled.insert("webkitRTCPeerConnection".to_owned());
        }
        disabled
    }

    fn socket_command(&mut self, tab: u64, seq: u64, id: u32, command: SocketCommand) {
        let message = match command {
            SocketCommand::Open { mut url, protocols } => {
                let Some(found) = self.pages.get(&tab) else { return };
                let (Some(page), csp) = (found.url.clone(), found.csp.clone()) else { return };
                let net = self.net_of(tab);
                upgrade_from(&page, &mut url);
                net.hsts().upgrade(&mut url);
                if !csp.allows(Kind::Connect, &url) {
                    log::line("[js error] Content-Security-Policy blocks a WebSocket");
                    let event = Incoming::Closed(1006, String::new());
                    return Self::send(&self.inner.proxy, SocketNews { tab, seq, id, event });
                }
                // Cookies only go to the page's own host.
                let same = url.host_str() == page.host_str();
                let client = if same { net.client() } else { net.anonymous_client() };
                let (sender, receiver) = unbounded_channel();
                self.sockets.insert((tab, seq, id), sender);
                let proxy = self.inner.proxy.clone();
                let origin = page.origin().ascii_serialization();
                if !self.is_private(tab) {
                    log::line(&format!("websocket {url}"));
                }
                self.runtime.spawn(socket::run(client, url, protocols, origin, receiver, move |event| {
                    Self::send(&proxy, SocketNews { tab, seq, id, event });
                }));
                return;
            }
            SocketCommand::Text(text) => Outgoing::Text(text),
            SocketCommand::Binary(bytes) => Outgoing::Binary(bytes),
            SocketCommand::Close { code, reason } => Outgoing::Close(code, reason),
        };
        match self.sockets.get(&(tab, seq, id)) {
            Some(sender) => drop(sender.send(message)),
            // Never opened: the address was refused.
            None => {
                let event = Incoming::Closed(1006, String::new());
                Self::send(&self.inner.proxy, SocketNews { tab, seq, id, event });
            }
        }
    }

    fn peer_order(&mut self, tab: u64, seq: u64, id: u32, command: &str, data: Vec<u8>) {
        let Some(order) = Order::parse(command, data) else { return };
        let key = (tab, seq, id);
        // A page does not need more than this; each one is a socket.
        if order.creates() && self.peers.keys().filter(|(t, ..)| *t == tab).count() < 128 {
            let (sender, receiver) = unbounded_channel();
            self.peers.insert(key, sender);
            let proxy = self.inner.proxy.clone();
            self.runtime.spawn(rtc::run(receiver, self.config.proxy(), move |news, data| {
                Self::send(&proxy, PeerNews { tab, seq, id, news: news.to_string(), data });
            }));
        }
        if let Some(sender) = self.peers.get(&key) {
            let _ = sender.send(order);
        }
    }

    fn peer_news(&mut self, news: &PeerNews) {
        let Some(page) = self.pages.get(&news.tab).filter(|p| p.seq == news.seq) else { return };
        if let Some(engine) = page.engine.borrow().as_ref() {
            engine.peer(news.id, &news.news, &news.data);
        }
        self.after_scripts();
        if let Some(view) = self.view() {
            view.poll();
            view.request_redraw();
        }
    }

    fn socket_news(&mut self, news: &SocketNews) {
        let Some(page) = self.pages.get(&news.tab).filter(|p| p.seq == news.seq) else { return };
        if let Some(engine) = page.engine.borrow().as_ref() {
            let event = match &news.event {
                Incoming::Open(protocol) => SocketEvent::Open { protocol: protocol.clone() },
                Incoming::Text(text) => SocketEvent::Text(text.clone()),
                Incoming::Binary(bytes) => SocketEvent::Binary(bytes.clone()),
                Incoming::Failed(error) => {
                    log::line(&format!("websocket failed: {error}"));
                    SocketEvent::Error
                }
                Incoming::Closed(code, reason) => {
                    self.sockets.remove(&(news.tab, news.seq, news.id));
                    SocketEvent::Closed { code: *code, reason: reason.clone() }
                }
            };
            engine.socket(news.id, event);
        }
        self.after_scripts();
        if let Some(view) = self.view() {
            view.poll();
            view.request_redraw();
        }
    }

    /// Does what scripts asked for and shows what they changed.
    /// Puts the text into the focused field, of the toolbar or of the page.
    #[cfg(all(unix, not(target_os = "android")))]
    fn paste(&mut self, window: WindowId, text: String) {
        use blitz_traits::events::{UiEvent, UiEventData};
        let Some(view) = self.view() else { return };
        view.doc.handle_ui_event(UiEvent::new(UiEventData::Paste(text), Default::default()));
        view.window.request_redraw();
        self.inner.proxy.send_event(BlitzShellEvent::Poll { window_id: window });
    }

    #[cfg(target_os = "android")]
    fn paste(&mut self, text: String) {
        use blitz_traits::events::{UiEvent, UiEventData};
        let Some(view) = self.view() else { return };
        view.doc.handle_ui_event(UiEvent::new(UiEventData::Paste(text), Default::default()));
        view.window.request_redraw();
    }

    fn after_scripts(&mut self) {
        let mut asked = Vec::new();
        let mut retitled = false;
        let mut renamed: Vec<(String, String)> = Vec::new();
        for (&tab, page) in &self.pages {
            let engine = page.engine.borrow();
            let Some(engine) = engine.as_ref() else { continue };
            asked.extend(engine.take_actions().into_iter().map(|a| (tab, page.seq, a)));
            let title = page.doc.as_ref().and_then(|d| {
                d.borrow().find_title_node().map(|n| n.text_content().trim().to_owned())
            });
            if let Some(title) = title.filter(|t| !t.is_empty())
                && let Some(state) = self.tabs.get_mut(tab)
                && state.title != title
            {
                if !state.private
                    && let Some(url) = state.url()
                {
                    renamed.push((url.to_string(), title.clone()));
                }
                state.title = title;
                retitled = true;
            }
        }
        self.sites.flush();
        // Sockets of pages that are gone close when their sender is dropped.
        self.sockets.retain(|(tab, seq, _), _| self.pages.get(tab).is_some_and(|p| p.seq == *seq));
        self.peers.retain(|(tab, seq, _), sender| !sender.is_closed() && self.pages.get(tab).is_some_and(|p| p.seq == *seq));
        for (tab, seq, action) in asked {
            match action {
                Action::Navigate(url) => {
                    let from = self.pages.get(&tab).and_then(|p| p.url.clone());
                    self.load_from(tab, Request::get(url), Visit::New, from);
                }
                Action::History { url, key, replace } => {
                    if let Some(state) = self.tabs.get_mut(tab) {
                        state.change_address(url.clone(), key, replace);
                    }
                    if let Some(page) = self.pages.get_mut(&tab) {
                        page.url = Some(url);
                    }
                    self.remember(tab);
                    retitled = true;
                }
                Action::Go(n) => self.go(tab, n),
                Action::Copy(text) => {
                    let active = self.tabs.active().is_some_and(|t| t.id == tab);
                    if active && self.used.is_some_and(|at| at.elapsed() < ACTIVATION) {
                        if let Some(view) = self.view() {
                            let _ = view.doc.inner().shell_provider.set_clipboard_text(text);
                        }
                    } else {
                        log::line("[js warn] clipboard write ignored: no recent click or key in this tab");
                    }
                }
                Action::Submit { url, body } => {
                    let Some(page) = self.pages.get(&tab) else { continue };
                    if !page.csp.allows(Kind::Form, &url) {
                        log::line("[js error] Content-Security-Policy blocks a form");
                        continue;
                    }
                    let from = page.url.clone();
                    let mut request = Request::get(url);
                    request.method = "POST".parse().unwrap_or_default();
                    request.content_type = Some("application/x-www-form-urlencoded".to_owned());
                    request.body = Body::Bytes(body.into_bytes().into());
                    self.load_from(tab, request, Visit::New, from);
                }
                Action::Socket { id, command } => self.socket_command(tab, seq, id, command),
                Action::Peer { id, command, data } => self.peer_order(tab, seq, id, &command, data),
                Action::Fetch { id, url, method, body, headers, .. } => {
                    self.fetch_for_script(tab, seq, Ask { id, url, method, body, headers })
                }
            }
        }
        if !renamed.is_empty() {
            for (url, title) in renamed {
                self.history.retitle(&url, &title);
            }
            self.history.save();
        }
        if retitled {
            self.refresh();
        }
    }

    /// Runs due timers and returns when the next one is.
    fn timers(&mut self) -> Option<Instant> {
        let mut ran = false;
        let mut next: Option<Instant> = None;
        for page in self.pages.values() {
            let engine = page.engine.borrow();
            let Some(engine) = engine.as_ref() else { continue };
            let Some(mut wait) = engine.next_timer() else { continue };
            if wait.is_zero() {
                engine.run_timers();
                ran = true;
                match engine.next_timer() {
                    Some(again) => wait = again.max(std::time::Duration::from_millis(4)),
                    None => continue,
                }
            }
            let due = Instant::now() + wait;
            next = Some(next.map_or(due, |n| n.min(due)));
        }
        if ran && let Some(view) = self.view() {
            view.poll();
            view.request_redraw();
        }
        next
    }

    fn navigate(&mut self, options: NavigationOptions) {
        if Some(options.source_document) == self.chrome_id() {
            return self.command(&options.url);
        }
        let source = self
            .pages
            .iter()
            .find(|(_, p)| p.doc_id == Some(options.source_document))
            .map(|(id, p)| (*id, p.internal));
        if let Some((tab, true)) = source {
            return self.internal_command(tab, &options.url);
        }
        // Web pages can only open web addresses, never toolbar commands.
        if !matches!(options.url.scheme(), "http" | "https" | "data") {
            return;
        }
        let from = source.and_then(|(tab, _)| self.pages.get(&tab)).and_then(|p| p.url.clone());
        if let Some((tab, _)) = source {
            let csp = self.pages.get(&tab).map(|p| p.csp.clone()).unwrap_or_default();
            if options.method == "POST" && !csp.allows(Kind::Form, &options.url) {
                return log::line("[js error] Content-Security-Policy blocks a form");
            }
            self.offer_password(tab, &options);
        }
        let tab = match source {
            Some((tab, _)) if options.target == NavigationTarget::Blank => {
                Some(if self.is_private(tab) { self.new_private_tab() } else { self.new_tab() })
            }
            other => other.map(|s| s.0),
        };
        if let Some(tab) = tab {
            // Loading clears the offer to save a password, which is for after.
            let login = self.login.take();
            self.load_from(tab, options.into_request(), Visit::New, from);
            if login.is_some() {
                self.login = login;
                self.refresh();
            }
        }
    }

    fn command(&mut self, url: &Url) {
        let mut parts = url.path().trim_start_matches('/').split('/');
        let name = parts.next().unwrap_or("");
        let id = parts.next().and_then(|s| s.parse().ok());
        match (name, id) {
            ("new", _) => {
                self.new_tab();
                self.refresh();
            }
            ("tab", Some(id)) => {
                self.tabs.select(id);
                self.refresh();
            }
            ("close", Some(id)) => {
                self.close_tab(id);
                self.refresh();
            }
            ("back" | "forward" | "reload", _) => self.step(name),
            ("go", _) => {
                let typed = url.query_pairs().find(|(k, _)| k == "q").map(|(_, v)| v.into_owned());
                let tab = self.tabs.active().map(|t| t.id);
                if let (Some(tab), Some(url)) = (tab, typed.and_then(|t| self.config.omnibox(&t))) {
                    self.load(tab, Request::get(url), Visit::New);
                }
            }
            ("menu", _) => self.open_internal("kyanite://settings"),
            ("password-save", _) => {
                if let Some(login) = self.login.take() {
                    self.passwords.keep(login);
                    self.passwords.save();
                }
                self.refresh();
            }
            ("password-never", _) => {
                if let Some(login) = self.login.take() {
                    self.passwords.never_for(login.origin);
                    self.passwords.save();
                }
                self.refresh();
            }
            ("password-skip", _) => {
                self.login = None;
                self.refresh();
            }
            _ => {}
        }
    }

    fn step(&mut self, direction: &str) {
        let Some(tab) = self.tabs.active() else { return };
        let id = tab.id;
        match direction {
            "back" => self.go(id, -1),
            "forward" => self.go(id, 1),
            _ => {
                if let Some((url, visit)) = tab.reload() {
                    self.load(id, Request::get(url), visit);
                }
            }
        }
    }

    /// `n` entries through the history of a tab.
    fn go(&mut self, tab: u64, n: i32) {
        let Some(step) = self.tabs.get_mut(tab).and_then(|t| t.step(n)) else { return };
        let Some(key) = step.same_document else {
            return self.load(tab, Request::get(step.url), Visit::At(step.index));
        };
        // The page made this entry itself: tell it, and load nothing.
        if let Some(state) = self.tabs.get_mut(tab) {
            state.traverse(step.index);
        }
        if let Some(page) = self.pages.get_mut(&tab) {
            page.url = Some(step.url.clone());
            if let Some(engine) = page.engine.borrow().as_ref() {
                engine.traverse(&step.url, key);
            }
        }
        self.after_scripts();
        self.refresh();
    }

    /// Shows a page of the browser in the active tab if it already shows one,
    /// else in a new tab.
    fn open_internal(&mut self, address: &str) {
        let Ok(url) = Url::parse(address) else { return };
        let active = self.tabs.active().map(|t| (t.id, t.url().is_none_or(|u| u.scheme() == "kyanite")));
        let tab = match active {
            Some((id, true)) => id,
            _ => self.new_tab(),
        };
        self.load(tab, Request::get(url), Visit::New);
    }

    /// A link or form of one of the browser's own pages.
    fn internal_command(&mut self, tab: u64, url: &Url) {
        if url.host_str() != Some("kyanite.invalid") {
            return;
        }
        let Some(command) = url.path().strip_prefix("/do/") else { return };
        let args: HashMap<String, String> = url.query_pairs().into_owned().collect();
        let arg = |name: &str| args.get(name).map(String::as_str).unwrap_or("");
        let index = arg("i").parse::<usize>().ok();
        let mut dialog = false;
        let mut problem = None;
        match command {
            "open" => {
                if let Ok(target) = Url::parse(arg("u"))
                    && matches!(target.scheme(), "http" | "https" | "data" | "kyanite")
                {
                    self.load(tab, Request::get(target), Visit::New);
                }
                return;
            }
            "incognito" => {
                self.new_private_tab();
                self.refresh();
                return;
            }
            "set" => {
                if !self.config.set(arg("key"), arg("value")) {
                    log::line(&format!("setting refused: {}", arg("key")));
                }
            }
            "reset" => self.config.reset(arg("key")),
            "engine-add" => {
                self.config.add_engine(arg("name"), arg("url"));
            }
            "engine-remove" => {
                let name = arg("name");
                self.config.engines.retain(|e| e.0 != name);
                if self.config.get("search.engine") == name {
                    self.config.reset("search.engine");
                }
            }
            "history-clear" => self.history.visits.clear(),
            "history-delete" => {
                if let Some(i) = index.filter(|&i| i < self.history.visits.len()) {
                    self.history.visits.remove(i);
                }
            }
            "downloads-clear" => self.downloads.files.clear(),
            "download-delete" => {
                if let Some(i) = index.filter(|&i| i < self.downloads.files.len()) {
                    self.downloads.files.remove(i);
                }
            }
            "cookie-delete" => self.net.jar().remove(Some(arg("domain")), Some(arg("name"))),
            "cookies-delete" => self.net.jar().remove(Some(arg("domain")), None),
            "cookies-clear" => self.net.jar().remove(None, None),
            "site-add" => {
                let typed = arg("host").trim();
                let address = if typed.contains("://") { typed.to_owned() } else { format!("https://{typed}") };
                if let Some(host) = Url::parse(&address).ok().and_then(|u| u.host_str().map(str::to_owned)) {
                    self.config.sites.entry(host).or_default();
                }
            }
            "site-toggle" => {
                if let Some(site) = self.config.sites.get_mut(arg("host")) {
                    match arg("what") {
                        "javascript" => site.no_javascript = !site.no_javascript,
                        "cookies" => site.no_cookies = !site.no_cookies,
                        "resources" => site.no_resources = !site.no_resources,
                        _ => {}
                    }
                }
            }
            "site-forget" => {
                self.config.sites.remove(arg("host"));
            }
            "password-reveal" => self.reveal = index,
            "password-delete" => {
                if let Some(i) = index {
                    self.passwords.remove(i);
                }
                self.reveal = None;
            }
            "never-remove" => self.passwords.ask_again(arg("origin")),
            "password-unlock" => {
                if !self.passwords.unlock(arg("master")) {
                    problem = Some(self.lang().t("Wrong master password", "Contraseña maestra incorrecta"));
                }
            }
            "password-lock" => {
                self.passwords.lock();
                self.reveal = None;
            }
            "password-master" => {
                if arg("master") != arg("repeat") {
                    problem = Some(self.lang().t("The two passwords differ", "Las dos contraseñas no coinciden"));
                } else if !arg("master").is_empty() {
                    self.passwords.set_master(arg("master"));
                }
            }
            "password-master-remove" => {
                self.passwords.set_master("");
            }
            "password-reset" => self.passwords.reset(),
            "storage-clear" => {
                self.sites.clear();
                self.private_sites.clear();
                self.sessions.clear();
            }
            "api-toggle" => {
                let name = arg("name").trim().to_owned();
                let mut disabled = self.config.disabled_apis();
                if !name.is_empty() && !disabled.remove(&name) {
                    disabled.insert(name);
                }
                let list: Vec<String> = disabled.into_iter().collect();
                self.config.set("developer.disabled_apis", &list.join(","));
            }
            "extension-add" => dialog = true,
            _ => return,
        }
        self.config.save();
        self.history.save();
        self.downloads.save();
        self.passwords.save();
        self.notice = self.apply_network().or(problem.map(str::to_owned));
        // Draw the page again, with what changed.
        let Some(state) = self.tabs.get_mut(tab) else { return };
        if let Some((current, visit)) = state.reload() {
            let seq = state.start();
            if state.commit(seq, current.clone(), visit) {
                self.show_internal(tab, seq, current, dialog);
            }
        }
    }

    /// Gives the network the current settings. Returns what was wrong, if so.
    fn apply_network(&mut self) -> Option<String> {
        let mut problem = self.net.configure(&self.config).err();
        if let Some(private) = &self.private_net {
            problem = private.configure(&self.config).err().or(problem);
        }
        problem
    }

    /// Fills in the login saved for the site of a tab.
    fn fill_password(&mut self, tab: u64) {
        let Some(page) = self.pages.get(&tab) else { return };
        let (Some(doc), Some(url)) = (&page.doc, &page.url) else { return };
        let Some(login) = self.passwords.find(&url.origin().ascii_serialization()) else { return };
        let mut doc = doc.borrow_mut();
        let Ok(Some(password)) = doc.query_selector("input[type=password]") else { return };
        let user = doc.query_selector("input[type=email], input[type=text], input:not([type])").ok().flatten();
        let value = || QualName::new(None, ns!(), LocalName::from("value"));
        doc.mutate().set_attribute(password, value(), &login.password);
        if let Some(user) = user {
            doc.mutate().set_attribute(user, value(), &login.user);
        }
    }

    /// Notices a form that sends a password and offers to remember it.
    fn offer_password(&mut self, tab: u64, options: &NavigationOptions) {
        if !self.config.on("privacy.offer_passwords") || self.is_private(tab) {
            return;
        }
        let Body::Form(form) = &options.document_resource else { return };
        let Some(page) = self.pages.get(&tab) else { return };
        let (Some(doc), Some(url)) = (&page.doc, &page.url) else { return };
        let Ok(doc) = doc.try_borrow() else { return };
        let names = |selector: &str| -> Vec<String> {
            let found = doc.query_selector_all(selector).unwrap_or_default();
            found
                .into_iter()
                .filter_map(|id| {
                    let element = doc.get_node(id)?.element_data()?;
                    element.attr(LocalName::from("name")).map(str::to_owned)
                })
                .collect()
        };
        let sent = |wanted: &[String]| {
            form.0.iter().find_map(|field| match &field.value {
                EntryValue::String(v) if wanted.contains(&field.name) && !v.is_empty() => Some(v.clone()),
                _ => None,
            })
        };
        let Some(password) = sent(&names("input[type=password]")) else { return };
        let user = sent(&names("input[type=email], input[type=text], input:not([type])")).unwrap_or_default();
        let login = Login { origin: url.origin().ascii_serialization(), user, password };
        if self.passwords.worth_asking(&login) {
            self.login = Some(login);
        }
    }

    /// The document of the active tab.
    fn active_document(&self) -> Option<Rc<RefCell<blitz_dom::BaseDocument>>> {
        let tab = self.tabs.active()?.id;
        self.pages.get(&tab)?.doc.clone()
    }

    fn tell_images(&mut self) {
        let mut any = false;
        for page in self.pages.values() {
            if let Some(engine) = page.engine.borrow().as_ref() {
                any |= engine.images_loaded();
            }
        }
        if any && let Some(view) = self.view() {
            view.poll();
            view.request_redraw();
        }
    }

    /// Loads what media elements ask for, draws their pictures and tells
    /// scripts what happened.
    fn media(&mut self) {
        let pages = &self.pages;
        self.players.retain(|seq, _| pages.values().any(|p| p.seq == seq));
        self.players.forget(|seq| pages.values().any(|p| p.seq == seq));
        let mut again = false;
        let mut redraw = false;
        let tabs: Vec<u64> = self.pages.keys().copied().collect();
        for tab in tabs {
            let net = self.net_of(tab);
            let Some(page) = self.pages.get(&tab) else { continue };
            let (Some(doc), Some(url), false) = (&page.doc, &page.url, page.internal) else { continue };
            let asked: Vec<(NodeId, String, f64)> =
                page.engine.borrow().as_ref().map(Engine::take_media_commands).unwrap_or_default();
            let streamed = page.engine.borrow().as_ref().map(Engine::take_streamed).unwrap_or_default();
            let mut done: Vec<(u32, u32, &str, Vec<f64>)> = Vec::new();
            for call in streamed {
                let source = self.players.source(page.seq, call.source);
                let mut answer = None;
                match call.command.as_str() {
                    "append" => {
                        answer = Some(if source.append(call.track, &call.data) { "update" } else { "full" });
                    }
                    "remove" => {
                        source.remove(call.track, call.a, call.b);
                        answer = Some("update");
                    }
                    "abort" => source.abort(call.track),
                    "offset" => source.set_offset(call.track, call.a),
                    "duration" => source.set_duration(call.a),
                    "end" => source.end(),
                    _ => {}
                }
                if let Some(name) = answer {
                    let ranges = source.ranges(call.track).into_iter().flat_map(|(a, b)| [a, b]).collect();
                    done.push((call.source, call.track, name, ranges));
                }
            }
            let clicked: Vec<NodeId> = page.media_clicks.borrow_mut().drain(..).collect();
            let news = {
                let Ok(mut doc) = doc.try_borrow_mut() else { continue };
                for id in doc.query_selector_all("video, audio").unwrap_or_default() {
                    let Some(src) = crate::media::source(&doc, id, url) else { continue };
                    if !page.csp.allows(Kind::Media, &src) {
                        continue;
                    }
                    if let Some(loading) = self.players.want(page.seq, id, src.clone()) {
                        if let Some(number) = crate::media::stream(&src) {
                            let waker = self.waker.clone();
                            let source = self.players.source(page.seq, number);
                            let player = Player::stream(source, move || App::send(&waker, MediaNews));
                            *loading.lock().unwrap_or_else(PoisonError::into_inner) = Some(player);
                            done.push((number, 0, "sourceopen", Vec::new()));
                            continue;
                        }
                        let (net, from, waker) = (net.clone(), url.clone(), self.waker.clone());
                        let proxy = self.inner.proxy.clone();
                        self.runtime.spawn(async move {
                            let mut address = src;
                            let client = net.for_resource(&from, &mut address);
                            let body = Net::bytes(&client, Request::get(address)).await;
                            let player = body
                                .ok()
                                .filter(|(_, bytes)| bytes.len() <= crate::media::MOST)
                                .and_then(|(_, bytes)| {
                                    let waker = waker.clone();
                                    Player::new(bytes.to_vec(), move || App::send(&waker, MediaNews))
                                });
                            if player.is_none() {
                                log::line("media: nothing playable");
                            }
                            *loading.lock().unwrap_or_else(PoisonError::into_inner) = Some(player);
                            App::send(&proxy, MediaNews);
                        });
                    }
                }
                for (id, name, value) in asked {
                    let command = match name.as_str() {
                        "play" => Command::Play,
                        "pause" => Command::Pause,
                        "seek" => Command::Seek(value),
                        "muted" => Command::Muted(value != 0.0),
                        _ => continue,
                    };
                    self.players.command(page.seq, id, command);
                }
                for id in clicked {
                    self.players.toggle(page.seq, id);
                }
                self.players.update(page.seq, &mut doc)
            };
            redraw |= news.redraw;
            again |= !done.is_empty();
            if let Some(engine) = page.engine.borrow().as_ref() {
                for (source, track, name, ranges) in done {
                    engine.stream_event(source, track, name, ranges);
                }
                for (id, name, s) in news.events {
                    let state = vec![s.position, s.duration, s.width.into(), s.height.into()];
                    engine.media_event(id, name, s.paused, state);
                }
            }
        }
        // Whoever heard of it may have asked for more.
        if again {
            App::send(&self.waker, MediaNews);
        }
        if let Some(why) = kyanite_media::NO_SOUND.lock().unwrap_or_else(PoisonError::into_inner).take() {
            log::line(&format!("media: no sound, {why}"));
        }
        if redraw && let Some(view) = self.view() {
            view.poll();
            view.request_redraw();
        }
    }

    /// Writes each video's place in the window, in physical pixels, once.
    fn tell_videos(&mut self) {
        let Some(view) = self.inner.windows.values_mut().next() else { return };
        let scale = view.window.scale_factor();
        let Some(page) = self.tabs.active().and_then(|t| self.pages.get(&t.id)) else { return };
        let (Some(doc), Some(outer)) = (&page.doc, view.doc.inner().get_client_bounding_rect(page.node)) else { return };
        let Ok(doc) = doc.try_borrow() else { return };
        for id in doc.query_selector_all("video").unwrap_or_default() {
            let Some(r) = doc.get_client_bounding_rect(id) else { continue };
            if r.width < 50.0 || r.height < 50.0 {
                continue;
            }
            let (x, y) = ((outer.x + r.x + r.width / 2.0) * scale, (outer.y + r.y + r.height / 2.0) * scale);
            // Again whenever it has moved: pages shift as adverts arrive.
            let fields = format!("\"x\":{x:.0},\"y\":{y:.0}");
            if self.told_videos.insert((page.seq, fields.clone())) {
                kyanite_perf::event("video.at", &format!("{id:?}"), &fields);
            }
        }
        // The cookie walls that keep a video from playing.
        for id in doc.query_selector_all("button").unwrap_or_default() {
            let text = doc.get_node(id).map(|n| n.text_content()).unwrap_or_default();
            if !["reject all", "rechazar todo"].contains(&text.trim().to_lowercase().as_str()) {
                continue;
            }
            let Some(r) = doc.get_client_bounding_rect(id).filter(|r| r.width > 0.0) else { continue };
            let (x, y) = ((outer.x + r.x + r.width / 2.0) * scale, (outer.y + r.y + r.height / 2.0) * scale);
            let fields = format!("\"x\":{x:.0},\"y\":{y:.0}");
            if self.told_videos.insert((page.seq, fields.clone())) {
                kyanite_perf::event("consent.at", "", &fields);
            }
        }
    }

    /// Scripts hear of scrolling however it happened: wheel, keys or bar.
    fn tell_scroll(&mut self) {
        let Some(tab) = self.tabs.active().map(|t| t.id) else { return };
        let Some(page) = self.pages.get(&tab) else { return };
        let Some(Ok(at)) = page.doc.as_ref().map(|d| d.try_borrow().map(|d| d.viewport_scroll())) else { return };
        let now = (page.seq, at.x, at.y);
        if now == self.scrolled {
            return;
        }
        // A new page starts at the top, which is not news.
        let news = now.0 == self.scrolled.0 || (now.1, now.2) != (0.0, 0.0);
        self.scrolled = now;
        if news && let Some(engine) = page.engine.borrow().as_ref() {
            engine.scrolled(now.1, now.2);
        }
    }

    /// Blitz does not build the anonymous table that `table { display: block }`
    /// needs (GitHub styles its tables so), and puts every row on one line.
    fn fix_tables(&mut self) {
        let Some(page) = self.active_document() else { return };
        let Ok(mut doc) = page.try_borrow_mut() else { return };
        let Ok(tables) = doc.query_selector_all("table") else { return };
        let broken: Vec<NodeId> = tables
            .into_iter()
            .filter(|&id| {
                doc.get_node(id).and_then(|n| n.display_style()).is_some_and(|display| {
                    display.inside() != DisplayInside::Table && display.inside() != DisplayInside::None
                })
            })
            .collect();
        if broken.is_empty() {
            return;
        }
        log::line(&format!("laying out {} block table(s) as tables", broken.len()));
        for id in broken {
            doc.set_style_property(id, "display", "table");
        }
        drop(doc);
        if let Some(view) = self.view() {
            view.poll();
            view.request_redraw();
        }
    }

    fn update_scrollbars(&mut self) {
        let page = self.active_document();
        let Some(view) = self.inner.windows.values_mut().next() else { return };
        let changed = self.scrollbars.update(&mut view.doc.inner_mut(), page.as_deref());
        if changed {
            view.poll();
            view.request_redraw();
        }
    }

    /// Dragging and clicking the scrollbars. True if the event was theirs.
    fn scrollbar_event(&mut self, event: &WindowEvent) -> bool {
        let Some(page) = self.active_document() else { return false };
        let Some(view) = self.inner.windows.values_mut().next() else { return false };
        let used = self.scrollbars.handle(event, &view.doc.inner(), &page);
        if used {
            view.request_redraw();
        }
        used
    }

    /// Ctrl+T, Ctrl+Shift+N, Ctrl+W, Ctrl+R, F5, Ctrl+H, Ctrl+J, Alt+Left,
    /// Alt+Right.
    fn shortcut(&mut self, key: &Key) -> bool {
        let ctrl = self.modifiers.control_key();
        let alt = self.modifiers.alt_key();
        match key {
            // An app has one page: no tabs to open, and closing it closes the window.
            Key::Character(c) if self.app_mode && ctrl && c.eq_ignore_ascii_case("w") => {
                self.net.jar().save();
                std::process::exit(0);
            }
            Key::Character(c) if self.app_mode && ctrl && ["n", "t", "h", "j"].iter().any(|k| c.eq_ignore_ascii_case(k)) => {}
            Key::Character(c) if ctrl && self.modifiers.shift_key() && c.eq_ignore_ascii_case("n") => {
                self.new_private_tab();
                self.refresh();
            }
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("h") => {
                self.open_internal("kyanite://settings/history")
            }
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("j") => {
                self.open_internal("kyanite://settings/downloads")
            }
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("t") => {
                self.new_tab();
                self.refresh();
            }
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("w") => {
                if let Some(id) = self.tabs.active().map(|t| t.id) {
                    self.close_tab(id);
                    self.refresh();
                }
            }
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("r") => self.step("reload"),
            // The system's back button or gesture.
            Key::Named(NamedKey::BrowserBack) => self.step("back"),
            Key::Named(NamedKey::F5) => self.step("reload"),
            Key::Named(NamedKey::ArrowLeft) if alt => self.step("back"),
            Key::Named(NamedKey::ArrowRight) if alt => self.step("forward"),
            _ => return false,
        }
        true
    }
}

#[cfg(target_os = "android")]
impl App {
    /// The on-screen keyboard follows the focus: up while a text field has it.
    fn show_keyboard(&mut self) {
        fn in_field(document: &blitz_dom::BaseDocument) -> bool {
            let Some(node) = document.get_focussed_node_id().and_then(|id| document.get_node(id)) else {
                return false;
            };
            if let Some(inner) = node.element_data().and_then(|e| e.sub_doc_data()) {
                return in_field(&inner.inner());
            }
            node.element_data().is_some_and(|e| e.text_input_data().is_some())
        }
        let wanted = self.view().is_some_and(|view| in_field(&view.doc.inner()));
        if wanted != self.keyboard_shown {
            self.keyboard_shown = wanted;
            crate::android::keyboard(wanted);
        }
    }

    /// A character from the on-screen keyboard, as a key press and release.
    fn typed(&mut self, code: u32) {
        use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent, UiEventData};
        use keyboard_types::{Code, Key, Location, Modifiers, NamedKey};
        let (key, physical, text) = match code {
            8 => (Key::Named(NamedKey::Backspace), Code::Backspace, None),
            13 => (Key::Named(NamedKey::Enter), Code::Enter, None),
            _ => {
                let Some(c) = char::from_u32(code) else { return };
                (Key::Character(c.to_string()), Code::Unidentified, Some(c.to_string().into()))
            }
        };
        let Some(view) = self.view() else { return };
        for state in [KeyState::Pressed, KeyState::Released] {
            let event = BlitzKeyEvent {
                key: key.clone(),
                code: physical,
                modifiers: Modifiers::empty(),
                location: Location::Standard,
                is_auto_repeating: false,
                is_composing: false,
                state,
                text: text.clone(),
            };
            let data = if state == KeyState::Pressed { UiEventData::KeyDown(event) } else { UiEventData::KeyUp(event) };
            view.doc.handle_ui_event(UiEvent::new(data, Default::default()));
        }
        view.window.request_redraw();
    }
}

impl ApplicationHandler for App {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        log::line("creating the window");
        self.inner.can_create_surfaces(event_loop);
        log::line("window created");
        #[cfg(target_os = "android")]
        let _ = crate::android::PROXY.set(self.waker.clone());
        if let Some(view) = self.view() {
            view.window.set_window_icon(crate::window_icon());
        }
        if let Some(start) = self.start.take() {
            let tab = self.new_tab();
            let start = if start.is_empty() { self.config.get("startup.page").to_owned() } else { start };
            match self.config.omnibox(&start) {
                Some(url) => self.load(tab, Request::get(url), Visit::New),
                None => self.refresh(),
            }
        }
    }

    fn destroy_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.inner.destroy_surfaces(event_loop);
    }

    fn window_event(&mut self, event_loop: &dyn ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if matches!(&event, WindowEvent::KeyboardInput { event: key, .. } if key.state == ElementState::Pressed)
            || matches!(event, WindowEvent::PointerButton { state: ElementState::Released, .. })
        {
            self.used = Some(std::time::Instant::now());
        }
        match &event {
            // Leave at once. Tearing down the window, the runtime and the network
            // by hand can hang and leave a process behind; the system frees it all.
            WindowEvent::CloseRequested => {
                log::line("close requested by the window manager; exiting");
                self.net.jar().save();
                std::process::exit(0);
            }
            WindowEvent::SurfaceResized(_) => self.resized = true,
            WindowEvent::Destroyed => log::line("window destroyed"),
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::KeyboardInput { event: key, .. }
                if key.state == ElementState::Pressed && self.shortcut(&key.logical_key) =>
            {
                return;
            }
            _ => {}
        }
        // A tap on a field whose keyboard was dismissed brings it back.
        #[cfg(target_os = "android")]
        if matches!(event, WindowEvent::PointerButton { state: ElementState::Released, .. }) {
            self.keyboard_shown = false;
        }
        if self.scrollbar_event(&event) {
            return;
        }
        // The first frame is where drawing problems show up: say when it starts.
        let first = matches!(event, WindowEvent::RedrawRequested) && !self.drawn;
        if first {
            log::line("drawing the first frame");
        }
        {
            let _span = matches!(event, WindowEvent::RedrawRequested).then(|| kyanite_perf::span("frame", ""));
            self.inner.window_event(event_loop, id, event);
        }
        if first {
            self.drawn = true;
            log::line("first frame drawn");
        }
    }

    fn proxy_wake_up(&mut self, event_loop: &dyn ActiveEventLoop) {
        while let Ok(event) = self.inner.event_queue.try_recv() {
            match event {
                BlitzShellEvent::Navigate(options) => self.navigate(*options),
                BlitzShellEvent::Embedder(data) => {
                    #[cfg(target_os = "android")]
                    if let Some(typed) = data.downcast_ref::<crate::android::Typed>() {
                        self.typed(typed.0);
                        continue;
                    }
                    #[cfg(all(unix, not(target_os = "android")))]
                    if let Some(Pasted(window, text)) = data.downcast_ref::<Pasted>() {
                        self.paste(*window, text.clone());
                        continue;
                    }
                    if let Some(loaded) = data.downcast_ref::<Loaded>() {
                        self.finish(loaded);
                    } else if let Some(ready) = data.downcast_ref::<ScriptsReady>() {
                        self.run_scripts(ready);
                    } else if let Some(news) = data.downcast_ref::<PeerNews>() {
                        self.peer_news(news);
                    } else if let Some(news) = data.downcast_ref::<SocketNews>() {
                        self.socket_news(news);
                    } else if let Some(response) = data.downcast_ref::<Response>() {
                        self.respond(response);
                    }
                }
                #[cfg(all(unix, not(target_os = "android")))]
                BlitzShellEvent::RequestClipboardText { window_id } if crate::clipboard::x11() => {
                    let proxy = self.inner.proxy.clone();
                    // Not on this thread: when the text is ours, this loop is who answers.
                    std::thread::spawn(move || {
                        if let Some(text) = crate::clipboard::read() {
                            proxy.send_event(BlitzShellEvent::Embedder(Arc::new(Pasted(window_id, text))));
                        }
                    });
                }
                // winit has no clipboard on Android.
                #[cfg(target_os = "android")]
                BlitzShellEvent::RequestClipboardText { .. } => {
                    if let Some(text) = crate::android::clipboard() {
                        self.paste(text);
                    }
                }
                #[cfg(target_os = "android")]
                BlitzShellEvent::SetClipboardText { text } => crate::android::set_clipboard(&text),
                other => self.inner.handle_blitz_shell_event(event_loop, other),
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &dyn ActiveEventLoop) {
        // Reset first, so an expired deadline does not spin the loop.
        event_loop.set_control_flow(ControlFlow::Wait);
        self.inner.about_to_wait(event_loop);
        self.tell_scroll();
        self.tell_images();
        if std::mem::take(&mut self.resized) {
            for page in self.pages.values() {
                if let Some(engine) = page.engine.borrow().as_ref() {
                    engine.resized();
                }
            }
        }
        let timer = self.timers();
        self.after_scripts();
        // After the scripts, to take what they have just asked for.
        self.media();
        self.fix_tables();
        self.update_scrollbars();
        if kyanite_perf::on() {
            self.tell_videos();
        }
        #[cfg(target_os = "android")]
        self.show_keyboard();
        if let Some(timer) = timer {
            let next = match event_loop.control_flow() {
                ControlFlow::WaitUntil(other) => other.min(timer),
                ControlFlow::Poll => return,
                ControlFlow::Wait => timer,
            };
            event_loop.set_control_flow(ControlFlow::WaitUntil(next));
        }
    }
}

/// `start` is what was given on the command line, if anything.
pub fn run(start: String, app_mode: bool) -> Result<(), Box<dyn std::error::Error>> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let _guard = runtime.enter();

    let event_loop = create_default_event_loop();
    let (proxy, receiver) = BlitzShellProxy::new(event_loop.create_proxy());
    let config = Config::load();
    let net = Arc::new(Net::new(Arc::new(proxy.clone()), &config, true)?);
    let waker = proxy.clone();
    let navigator = Arc::new(Navigator(proxy.clone()));

    #[cfg(not(target_os = "android"))]
    let shell = chrome::SHELL.to_owned();
    // Keep the tabs below the status bar.
    #[cfg(target_os = "android")]
    let shell = format!(
        "{}<style>body{{box-sizing:border-box;padding-top:{}px}}</style>",
        chrome::SHELL,
        crate::android::top_inset()
    );
    let chrome_document = HtmlDocument::from_markup(
        &shell,
        DocumentConfig {
            font_ctx: Some(chrome::fonts()),
            base_url: Some(chrome::BASE.into()),
            navigation_provider: Some(navigator.clone()),
            html_parser_provider: Some(Arc::new(HtmlProvider)),
            ..Default::default()
        },
    );
    let mut inner = BlitzApplication::new(proxy, receiver);
    inner.add_window(WindowConfig::new(
        Box::new(chrome_document) as _,
        VelloCpuWindowRenderer::new(),
    ));

    let app = App {
        inner,
        runtime,
        net,
        private_net: None,
        waker,
        config,
        history: History::load(),
        downloads: Downloads::load(),
        passwords: Passwords::load(),
        sites: Sites::load(),
        private_sites: Sites::in_memory(),
        sessions: Default::default(),
        sockets: Default::default(),
        peers: Default::default(),
        login: None,
        reveal: None,
        navigator,
        tabs: Tabs::default(),
        pages: HashMap::new(),
        modifiers: ModifiersState::default(),
        used: None,
        app_mode,
        drawn: false,
        start: Some(start),
        notice: None,
        scrollbars: Scrollbars::default(),
        scrolled: (0, 0.0, 0.0),
        resized: false,
        #[cfg(target_os = "android")]
        keyboard_shown: false,
        players: Players::default(),
        told_videos: Default::default(),
    };
    let result = event_loop.run_app(Box::new(app));
    log::line(&format!("event loop ended: {result:?}"));
    // As above: do not wait for background work on the way out.
    std::process::exit(if result.is_ok() { 0 } else { 1 });
}
