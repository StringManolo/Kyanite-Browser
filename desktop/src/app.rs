//! Event loop: keeps the toolbar, the tabs and their documents in step.

use std::collections::HashMap;
use std::sync::Arc;

use anyrender_vello_cpu::VelloCpuWindowRenderer;
use blitz_dom::{Document, DocumentConfig, LocalName, NodeId, QualName, ns};
use blitz_html::{HtmlDocument, HtmlProvider};
use blitz_net::Provider;
use blitz_shell::{
    BlitzApplication, BlitzShellEvent, BlitzShellProxy, View, WindowConfig,
    create_default_event_loop,
};
use blitz_traits::navigation::{NavigationOptions, NavigationProvider, NavigationTarget};
use blitz_traits::net::{NetProvider, Request};
use kyanite_core::tabs::{Tabs, Visit};
use kyanite_core::{escape, parse_address};
use url::Url;
use winit_core::application::ApplicationHandler;
use winit_core::event::{ElementState, WindowEvent};
use winit_core::event_loop::ActiveEventLoop;
use winit_core::keyboard::{Key, ModifiersState, NamedKey};
use winit_core::window::WindowId;

use crate::chrome;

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
    result: Result<(Url, String), String>,
}

/// Where the document of a tab lives.
struct Page {
    node: NodeId,
    doc_id: Option<usize>,
}

struct App {
    inner: BlitzApplication<VelloCpuWindowRenderer>,
    runtime: tokio::runtime::Runtime,
    net: Arc<Provider>,
    navigator: Arc<Navigator>,
    tabs: Tabs,
    pages: HashMap<u64, Page>,
    modifiers: ModifiersState,
    start: Option<Url>,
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
                self.pages.insert(id, Page { node, doc_id: None });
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
        let html = chrome::toolbar(&self.tabs);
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
        let (net, proxy, url) = (self.net.clone(), self.inner.proxy.clone(), request.url.clone());
        self.runtime.spawn(async move {
            let result = kyanite_core::fetch(net, request).await;
            let loaded = Loaded { tab, seq, visit, url, result };
            proxy.send_event(BlitzShellEvent::Embedder(Arc::new(loaded)));
        });
        self.refresh();
    }

    fn finish(&mut self, loaded: &Loaded) {
        let (url, html) = match &loaded.result {
            Ok((url, html)) => (url.clone(), html.clone()),
            Err(error) => (
                loaded.url.clone(),
                format!(
                    "<title>Error</title><h1>No se pudo cargar</h1><p>{}<p><code>{}</code>",
                    escape(loaded.url.as_str()),
                    escape(error)
                ),
            ),
        };
        let Some(state) = self.tabs.get_mut(loaded.tab) else { return };
        if !state.commit(loaded.seq, url.clone(), loaded.visit) {
            return;
        }
        let Some(view) = self.inner.windows.values_mut().next() else { return };
        let Some(page) = self.pages.get_mut(&loaded.tab) else { return };

        let shell_provider = view.doc.inner().shell_provider.clone();
        let document = HtmlDocument::from_markup(
            &html,
            DocumentConfig {
                base_url: Some(url.to_string()),
                net_provider: Some(self.net.clone() as Arc<dyn NetProvider>),
                navigation_provider: Some(self.navigator.clone()),
                html_parser_provider: Some(Arc::new(HtmlProvider)),
                shell_provider: Some(shell_provider),
                ..Default::default()
            },
        );
        state.title = document
            .find_title_node()
            .map(|n| n.text_content().trim().to_owned())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| url.host_str().unwrap_or("Página").to_owned());
        page.doc_id = Some(document.id());
        view.doc.inner_mut().set_sub_document(page.node, Box::new(document));
        self.refresh();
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
        self.inner.window_event(event_loop, id, event);
    }

    fn proxy_wake_up(&mut self, event_loop: &dyn ActiveEventLoop) {
        while let Ok(event) = self.inner.event_queue.try_recv() {
            match event {
                BlitzShellEvent::Navigate(options) => self.navigate(*options),
                BlitzShellEvent::Embedder(data) => {
                    if let Some(loaded) = data.downcast_ref::<Loaded>() {
                        self.finish(loaded);
                    }
                }
                other => self.inner.handle_blitz_shell_event(event_loop, other),
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.inner.about_to_wait(event_loop);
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
    let net = Arc::new(Provider::new(Some(Arc::new(proxy.clone()))));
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
    };
    event_loop.run_app(Box::new(app))?;
    Ok(())
}
