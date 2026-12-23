//! Event loop: keeps the toolbar, the tabs and their documents in step.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use anyrender_vello_cpu::VelloCpuWindowRenderer;
use blitz_dom::{DocumentConfig, LocalName, NodeId, QualName, ns};
use blitz_html::{HtmlDocument, HtmlProvider};
use blitz_shell::{
    BlitzApplication, BlitzShellEvent, BlitzShellProxy, View, WindowConfig,
    create_default_event_loop,
};
use blitz_traits::navigation::{NavigationOptions, NavigationProvider, NavigationTarget};
use blitz_traits::net::{NetProvider, Request};
use kyanite_core::net::{Fetched, Net};
use kyanite_core::tabs::{Tabs, Visit};
use kyanite_core::{escape, log, parse_address};
use kyanite_js::{Action, Engine, PageDocument, Script, scripts};
use url::Url;
use winit_core::application::ApplicationHandler;
use winit_core::event::{ElementState, WindowEvent};
use winit_core::event_loop::{ActiveEventLoop, ControlFlow};
use winit_core::keyboard::{Key, ModifiersState, NamedKey};
use winit_core::window::WindowId;

use crate::chrome;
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
    sources: Vec<String>,
}

/// The answer to a script's `fetch`.
struct Response {
    tab: u64,
    seq: u64,
    id: u32,
    status: u16,
    body: String,
}

/// Where the document of a tab lives.
struct Page {
    node: NodeId,
    doc_id: Option<usize>,
    /// Load that produced the document; replies for older ones are dropped.
    seq: u64,
    url: Option<Url>,
    doc: Option<Rc<RefCell<blitz_dom::BaseDocument>>>,
    engine: Rc<RefCell<Option<Engine>>>,
}

struct App {
    inner: BlitzApplication<VelloCpuWindowRenderer>,
    runtime: tokio::runtime::Runtime,
    net: Arc<Net>,
    navigator: Arc<Navigator>,
    tabs: Tabs,
    pages: HashMap<u64, Page>,
    modifiers: ModifiersState,
    start: Option<Url>,
    /// Shown in the toolbar until the next load.
    notice: Option<String>,
    scrollbars: Scrollbars,
}

impl App {
    fn view(&mut self) -> Option<&mut View<VelloCpuWindowRenderer>> {
        self.inner.windows.values_mut().next()
    }

    fn chrome_id(&mut self) -> Option<usize> {
        self.view().map(|v| v.doc.id())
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
                let page = Page { node, doc_id: None, seq: 0, url: None, doc: None, engine: Rc::default() };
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
        if self.tabs.active().is_none() {
            self.new_tab();
        }
    }

    /// Redraws the toolbar and shows only the active page.
    fn refresh(&mut self) {
        let html = chrome::toolbar(&self.tabs, self.notice.as_deref());
        let active = self.tabs.active().map(|t| (t.id, t.title.clone()));
        let nodes: Vec<(u64, NodeId)> = self.pages.iter().map(|(id, p)| (*id, p.node)).collect();
        let Some(view) = self.view() else { return };
        {
            let mut doc = view.doc.inner_mut();
            if let Ok(Some(bar)) = doc.query_selector("#bar") {
                doc.mutate().set_inner_html(bar, &html);
            }
            for (id, node) in nodes {
                let show = active.as_ref().is_some_and(|a| a.0 == id);
                doc.set_style_property(node, "display", if show { "block" } else { "none" });
            }
        }
        if let Some((_, title)) = active {
            view.window.set_title(&format!("{title} - Kyanite Browser"));
        }
        view.poll();
        view.request_redraw();
    }

    fn load(&mut self, tab: u64, request: Request, visit: Visit) {
        let Some(state) = self.tabs.get_mut(tab) else { return };
        let seq = state.start();
        log::line(&format!("loading {}", request.url));
        self.notice = None;
        let (client, proxy, url) = (self.net.client(), self.inner.proxy.clone(), request.url.clone());
        self.runtime.spawn(async move {
            let result = Net::navigate(client, request).await;
            let loaded = Loaded { tab, seq, visit, url, result };
            proxy.send_event(BlitzShellEvent::Embedder(Arc::new(loaded)));
        });
        self.refresh();
    }

    fn send<T: Send + Sync + 'static>(proxy: &BlitzShellProxy, value: T) {
        proxy.send_event(BlitzShellEvent::Embedder(Arc::new(value)));
    }

    fn finish(&mut self, loaded: &Loaded) {
        let (url, html) = match &loaded.result {
            Ok(Fetched::Page { url, html }) => (url.clone(), html.clone()),
            Ok(Fetched::Download { path, bytes }) => return self.downloaded(loaded, path, *bytes),
            Err(error) => (
                loaded.url.clone(),
                format!(
                    "<title>Error</title><h1>This page could not be loaded</h1><p>{}<p><code>{}</code>",
                    escape(loaded.url.as_str()),
                    escape(error)
                ),
            ),
        };
        let Some(state) = self.tabs.get_mut(loaded.tab) else { return };
        if !state.commit(loaded.seq, url.clone(), loaded.visit) {
            return;
        }
        self.show(loaded.tab, loaded.seq, url, &html);
    }

    /// The tab keeps its page; only the notice is new.
    fn downloaded(&mut self, loaded: &Loaded, path: &std::path::Path, bytes: u64) {
        let Some(state) = self.tabs.get_mut(loaded.tab) else { return };
        if !state.cancel(loaded.seq) {
            return;
        }
        let empty = state.url().is_none();
        let notice = format!("Downloaded: {} ({} KiB)", path.display(), bytes.div_ceil(1024));
        if empty {
            state.title = "Download".into();
            let html = format!("<title>Download</title><p>{}", escape(&notice));
            self.show(loaded.tab, loaded.seq, loaded.url.clone(), &html);
        } else {
            self.notice = Some(notice);
            self.refresh();
        }
    }

    /// Builds the document of a tab and starts its scripts.
    fn show(&mut self, tab: u64, seq: u64, url: Url, html: &str) {
        let Some(view) = self.inner.windows.values_mut().next() else { return };
        let Some(page) = self.pages.get_mut(&tab) else { return };

        let shell_provider = view.doc.inner().shell_provider.clone();
        log::line(&format!("parsing {} bytes from {url}", html.len()));
        let document = HtmlDocument::from_markup(
            html,
            DocumentConfig {
                base_url: Some(url.to_string()),
                // KYANITE_NO_RESOURCES=1: no styles, images or fonts.
                net_provider: (!disabled("KYANITE_NO_RESOURCES"))
                    .then(|| self.net.clone() as Arc<dyn NetProvider>),
                navigation_provider: Some(self.navigator.clone()),
                html_parser_provider: Some(Arc::new(HtmlProvider)),
                shell_provider: Some(shell_provider),
                ..Default::default()
            },
        )
        .into_inner();
        let found = scripts(&document, &url);
        let title = document
            .find_title_node()
            .map(|n| n.text_content().trim().to_owned())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| url.host_str().unwrap_or("Page").to_owned());
        page.doc_id = Some(document.id());
        page.seq = seq;
        page.url = Some(url);
        page.engine = Rc::default();
        let document = Rc::new(RefCell::new(document));
        page.doc = Some(document.clone());
        let wrapper = PageDocument { doc: document, engine: page.engine.clone() };
        view.doc.inner_mut().set_sub_document(page.node, Box::new(wrapper));
        if let Some(state) = self.tabs.get_mut(tab) {
            state.title = title;
        }
        self.refresh();
        log::line("document shown");

        // KYANITE_NO_JS=1: pages run no scripts.
        if !found.is_empty() && !disabled("KYANITE_NO_JS") {
            let (client, proxy) = (self.net.client(), self.inner.proxy.clone());
            self.runtime.spawn(async move {
                // All at once, then run in document order.
                let tasks: Vec<_> = found
                    .into_iter()
                    .map(|script| {
                        let client = client.clone();
                        tokio::spawn(async move {
                            match script {
                                Script::Inline(code) => Some(code),
                                Script::External(url) => Net::bytes(&client, Request::get(url))
                                    .await
                                    .map(|(_, body)| String::from_utf8_lossy(&body).into_owned())
                                    .map_err(|e| eprintln!("[js error] script: {e}"))
                                    .ok(),
                            }
                        })
                    })
                    .collect();
                let mut sources = Vec::new();
                for task in tasks {
                    sources.extend(task.await.ok().flatten());
                }
                Self::send(&proxy, ScriptsReady { tab, seq, sources });
            });
        }
    }

    fn run_scripts(&mut self, ready: &ScriptsReady) {
        let Some(page) = self.pages.get(&ready.tab).filter(|p| p.seq == ready.seq) else { return };
        let (Some(doc), Some(url)) = (page.doc.clone(), page.url.clone()) else { return };
        let engine = match Engine::new(doc, &url) {
            Ok(engine) => engine,
            Err(error) => return log::line(&format!("[js error] could not start: {error}")),
        };
        for (i, source) in ready.sources.iter().enumerate() {
            log::line(&format!("script {}/{} ({} bytes)", i + 1, ready.sources.len(), source.len()));
            engine.run(url.as_str(), source);
        }
        engine.loaded();
        *page.engine.borrow_mut() = Some(engine);
        self.after_scripts();
    }

    fn respond(&mut self, response: &Response) {
        let Some(page) = self.pages.get(&response.tab).filter(|p| p.seq == response.seq) else { return };
        if let Some(engine) = page.engine.borrow().as_ref() {
            engine.respond(response.id, response.status, &response.body);
        }
        self.after_scripts();
    }

    fn fetch_for_script(&mut self, tab: u64, seq: u64, id: u32, url: Url, method: String, body: String) {
        let (client, proxy) = (self.net.client(), self.inner.proxy.clone());
        self.runtime.spawn(async move {
            let origin = url.origin();
            let request = client.request(method.parse().unwrap_or_default(), url).body(body);
            let (status, body) = match request.send().await {
                // A redirect must not leave the origin either.
                Ok(r) if r.url().origin() != origin => (0, "redirect to another origin".to_owned()),
                Ok(r) => (r.status().as_u16(), r.text().await.unwrap_or_default()),
                Err(e) => (0, e.to_string()),
            };
            Self::send(&proxy, Response { tab, seq, id, status, body });
        });
    }

    /// Does what scripts asked for and shows what they changed.
    fn after_scripts(&mut self) {
        let mut asked = Vec::new();
        let mut retitled = false;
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
                state.title = title;
                retitled = true;
            }
        }
        for (tab, seq, action) in asked {
            match action {
                Action::Navigate(url) => self.load(tab, Request::get(url), Visit::New),
                Action::Fetch { id, url, method, body } => {
                    self.fetch_for_script(tab, seq, id, url, method, body)
                }
            }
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
        // Web pages can only open web addresses, never toolbar commands.
        if !matches!(options.url.scheme(), "http" | "https" | "data") {
            return;
        }
        let tab = if options.target == NavigationTarget::Blank {
            Some(self.new_tab())
        } else {
            self.pages
                .iter()
                .find(|(_, p)| p.doc_id == Some(options.source_document))
                .map(|(id, _)| *id)
        };
        if let Some(tab) = tab {
            self.load(tab, options.into_request(), Visit::New);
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
                if let (Some(tab), Some(Ok(url))) = (tab, typed.map(|t| parse_address(&t))) {
                    self.load(tab, Request::get(url), Visit::New);
                }
            }
            _ => {}
        }
    }

    fn step(&mut self, direction: &str) {
        let Some(tab) = self.tabs.active() else { return };
        let target = match direction {
            "back" => tab.back(),
            "forward" => tab.forward(),
            _ => tab.reload(),
        };
        if let Some((url, visit)) = target {
            self.load(tab.id, Request::get(url), visit);
        }
    }

    /// The document of the active tab.
    fn active_document(&self) -> Option<Rc<RefCell<blitz_dom::BaseDocument>>> {
        let tab = self.tabs.active()?.id;
        self.pages.get(&tab)?.doc.clone()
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

    /// Ctrl+T, Ctrl+W, Ctrl+R, F5, Alt+Left, Alt+Right.
    fn shortcut(&mut self, key: &Key) -> bool {
        let ctrl = self.modifiers.control_key();
        let alt = self.modifiers.alt_key();
        match key {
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
            Key::Named(NamedKey::F5) => self.step("reload"),
            Key::Named(NamedKey::ArrowLeft) if alt => self.step("back"),
            Key::Named(NamedKey::ArrowRight) if alt => self.step("forward"),
            _ => return false,
        }
        true
    }
}

impl ApplicationHandler for App {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.inner.can_create_surfaces(event_loop);
        if let Some(view) = self.view() {
            view.window.set_window_icon(crate::window_icon());
        }
        if let Some(url) = self.start.take() {
            let tab = self.new_tab();
            self.load(tab, Request::get(url), Visit::New);
        }
    }

    fn destroy_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.inner.destroy_surfaces(event_loop);
    }

    fn window_event(&mut self, event_loop: &dyn ActiveEventLoop, id: WindowId, event: WindowEvent) {
        match &event {
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::KeyboardInput { event: key, .. }
                if key.state == ElementState::Pressed && self.shortcut(&key.logical_key) =>
            {
                return;
            }
            _ => {}
        }
        if self.scrollbar_event(&event) {
            return;
        }
        self.inner.window_event(event_loop, id, event);
    }

    fn proxy_wake_up(&mut self, event_loop: &dyn ActiveEventLoop) {
        while let Ok(event) = self.inner.event_queue.try_recv() {
            match event {
                BlitzShellEvent::Navigate(options) => self.navigate(*options),
                BlitzShellEvent::Embedder(data) => {
                    if let Some(loaded) = data.downcast_ref::<Loaded>() {
                        self.finish(loaded);
                    } else if let Some(ready) = data.downcast_ref::<ScriptsReady>() {
                        self.run_scripts(ready);
                    } else if let Some(response) = data.downcast_ref::<Response>() {
                        self.respond(response);
                    }
                }
                other => self.inner.handle_blitz_shell_event(event_loop, other),
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &dyn ActiveEventLoop) {
        // Reset first, so an expired deadline does not spin the loop.
        event_loop.set_control_flow(ControlFlow::Wait);
        self.inner.about_to_wait(event_loop);
        let timer = self.timers();
        self.after_scripts();
        self.update_scrollbars();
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

pub fn run(start: Url) -> Result<(), Box<dyn std::error::Error>> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let _guard = runtime.enter();

    let event_loop = create_default_event_loop();
    let (proxy, receiver) = BlitzShellProxy::new(event_loop.create_proxy());
    let net = Arc::new(Net::new(Arc::new(proxy.clone()))?);
    let navigator = Arc::new(Navigator(proxy.clone()));

    let chrome_document = HtmlDocument::from_markup(
        chrome::SHELL,
        DocumentConfig {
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
        navigator,
        tabs: Tabs::default(),
        pages: HashMap::new(),
        modifiers: ModifiersState::default(),
        start: Some(start),
        notice: None,
        scrollbars: Scrollbars::default(),
    };
    event_loop.run_app(Box::new(app))?;
    Ok(())
}
