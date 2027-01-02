//! One QuickJS runtime per page, with limits so a script cannot hang the
//! browser. Natives work on small integer handles instead of node ids.

use std::cell::{Cell, RefCell};
use std::collections::{HashSet, BTreeMap, HashMap, VecDeque};
use std::rc::Rc;
use std::time::{Duration, Instant};

use blitz_dom::{BaseDocument, LocalName, NodeData, NodeId, QualName, ns};
use blitz_dom::node::ImageData;
use rquickjs::context::EvalOptions;
use rquickjs::{TypedArray, CatchResultExt, Context, Ctx, Function, Runtime};
use url::Url;

use kyanite_core::csp::Kind;
use crate::Csp;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use crate::modules::{self, Fetch, ImportMap, Modules, Sources};
use crate::worker::{self, FromWorker, ToWorker, Worker};

/// The most one page's scripts may hold: a quarter of the device's memory,
/// within bounds. YouTube alone needs well over 100 MB, and QuickJS collects
/// its cycles only after growing by half, so a tight limit is hit with garbage
/// still in it.
fn memory_limit() -> usize {
    const MB: usize = 1024 * 1024;
    let total = std::fs::read_to_string("/proc/meminfo").ok().and_then(|info| {
        let line = info.lines().find_map(|l| l.strip_prefix("MemTotal:"))?;
        line.split_whitespace().next()?.parse::<u64>().ok()
    });
    // Kilobytes; unknown counts as 3 GB.
    let quarter = total.unwrap_or(3 << 20) / 4 / 1024;
    quarter.clamp(384, 1024) as usize * MB
}
/// Longest a single turn (script, event or timer) may run. Large bundles are
/// slow to start on a phone.
// Long enough for a phone interpreting a large page's start-up.
#[cfg(not(test))]
const TURN: Duration = Duration::from_secs(30);
#[cfg(test)]
const TURN: Duration = Duration::from_secs(3);
const PRELUDE: &str = include_str!("prelude.js");
const WEBAPI: &str = include_str!("webapi.js");
const COMPAT: &str = include_str!("compat.js");
const INTL: &str = include_str!("intl.js");
/// document.evaluate, on the xpath library (MIT, see xpath.LICENSE), which is
/// only compiled when a page first asks for it.
const XPATH: &str = include_str!("xpath.js");

/// Times every native call, for `KYANITE_PERF_DOM`. It slows scripts down.
const DOM_TIMING: &str = r#"{
  const now = globalThis.__perfNow, stats = new Map();
  for (const name of Object.getOwnPropertyNames(globalThis)) {
    const call = globalThis[name];
    if (!name.startsWith("__") || name === "__perfNow" || name === "__htmlDda" || typeof call !== "function") continue;
    globalThis[name] = function (...args) {
      const start = now();
      try { return call.apply(this, args); } finally {
        let s = stats.get(name);
        if (!s) stats.set(name, s = [0, 0]);
        s[0]++; s[1] += now() - start;
      }
    };
  }
  globalThis.__domStats = () => {
    const out = JSON.stringify(Object.fromEntries(stats));
    stats.clear();
    return out;
  };
}"#;

/// Common web APIs: what a script mentions, and the expression that must exist.
const WANTED: &[(&str, &str)] = &[
    (".evaluate(", "document.evaluate"), ("createTreeWalker", "document.createTreeWalker"),
    ("createRange", "document.createRange"), ("execCommand", "document.execCommand"),
    ("elementFromPoint", "document.elementFromPoint"), ("startViewTransition", "document.startViewTransition"),
    ("importNode", "document.importNode"), ("adoptedStyleSheets", "document.adoptedStyleSheets"),
    (".animate(", "document.createElement('div').animate"), (".getAnimations", "document.createElement('div').getAnimations"),
    ("attachShadow", "document.createElement('div').attachShadow"), ("showModal", "document.createElement('dialog').showModal"),
    ("showPopover", "document.createElement('div').showPopover"), ("checkVisibility", "document.createElement('div').checkVisibility"),
    ("ResizeObserver", "globalThis.ResizeObserver"), ("IntersectionObserver", "globalThis.IntersectionObserver"),
    ("PerformanceObserver", "globalThis.PerformanceObserver"), ("ReportingObserver", "globalThis.ReportingObserver"),
    ("requestIdleCallback", "globalThis.requestIdleCallback"), ("structuredClone", "globalThis.structuredClone"),
    ("indexedDB", "globalThis.indexedDB"), ("caches.", "globalThis.caches"),
    ("serviceWorker", "navigator.serviceWorker"), ("sendBeacon", "navigator.sendBeacon"),
    ("mediaDevices", "navigator.mediaDevices"), ("permissions", "navigator.permissions"),
    ("userActivation", "navigator.userActivation"), ("mediaCapabilities", "navigator.mediaCapabilities"),
    ("mediaSession", "navigator.mediaSession"), ("Notification", "globalThis.Notification"),
    ("BroadcastChannel", "globalThis.BroadcastChannel"), ("SharedWorker", "globalThis.SharedWorker"),
    ("OffscreenCanvas", "globalThis.OffscreenCanvas"), ("createImageBitmap", "globalThis.createImageBitmap"),
    ("WebGLRenderingContext", "globalThis.WebGLRenderingContext"), ("CompressionStream", "globalThis.CompressionStream"),
    ("TextDecoderStream", "globalThis.TextDecoderStream"), ("DOMParser", "globalThis.DOMParser"),
    ("XMLSerializer", "globalThis.XMLSerializer"), ("getSelection", "globalThis.getSelection"),
    ("visualViewport", "globalThis.visualViewport"), ("FontFace", "globalThis.FontFace"),
    ("EventSource", "globalThis.EventSource"), ("reportError", "globalThis.reportError"),
];
/// Without `'unsafe-eval'`, text does not turn into code.
const NO_EVAL: &str = r#"(() => {
  const refused = () => { throw new EvalError("blocked by the page's Content-Security-Policy"); };
  for (const sample of [function () {}, async function () {}, function* () {}, async function* () {}])
    Object.defineProperty(Object.getPrototypeOf(sample), "constructor", { value: refused, configurable: true });
  const blocked = function Function() { refused(); };
  blocked.prototype = Object.getPrototypeOf(function () {});
  Object.defineProperty(blocked.prototype, "constructor", { value: blocked, configurable: true });
  globalThis.Function = blocked;
  globalThis.eval = function () { refused(); };
})();"#;

fn utf8_encode<'js>(ctx: Ctx<'js>, text: String) -> rquickjs::Result<TypedArray<'js, u8>> {
    TypedArray::new(ctx, text.into_bytes())
}

/// Classic scripts are sloppy mode unless they say "use strict", but
/// `rquickjs` evaluates in strict mode by default: then `name = value` without
/// a declaration throws, and so does a write to a read-only property.
fn eval_classic(ctx: &Ctx<'_>, name: &str, code: &str) -> rquickjs::Result<()> {
    let mut options = EvalOptions::default();
    options.strict = false;
    // Stack traces then say which script, not `eval_script`.
    options.filename = Some(name.to_owned());
    ctx.eval_with_options(code, options)
}
/// Most messages between a page and its workers handled in one go.
const MAX_MESSAGES: usize = 500;
/// Fetch ids of worker `n` start at `n * WORKER_IDS`.
const WORKER_IDS: u32 = 1_000_000;
/// Most one origin may keep in each of its storages.
const QUOTA: usize = 5 * 1024 * 1024;

/// The entries an origin keeps.
pub type Area = Rc<RefCell<BTreeMap<String, String>>>;

/// What scripts keep. Without one given by the browser, it is forgotten with
/// the page.
#[derive(Clone, Default)]
pub struct Storage {
    pub local: Area,
    pub session: Area,
    /// Where `indexedDB` puts its databases.
    pub databases: Area,
}

impl Storage {
    fn area(&self, index: u8) -> &Area {
        match index {
            0 => &self.local,
            1 => &self.session,
            _ => &self.databases,
        }
    }
}

enum WorkerOp {
    Start { id: u32, url: Url, module: bool, name: String },
    ToWorker { id: u32, data: String },
    ToPage { id: u32, data: String },
    Stop { id: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DialogKind {
    Alert,
    Confirm,
    Prompt,
}

/// Asks the user and waits: the message and the proposed answer of `prompt`.
/// `None` is "cancel".
pub type Dialogs = Rc<dyn Fn(DialogKind, &str, &str) -> Option<String>>;

/// The cookie jar as `document.cookie` sees it.
pub struct Cookies {
    pub read: Box<dyn Fn() -> String>,
    pub write: Box<dyn Fn(&str)>,
}

/// Something a script asked the browser to do.
#[derive(Debug, PartialEq)]
pub enum Action {
    Navigate(Url),
    /// `navigator.clipboard.writeText`; the host decides whether to obey.
    Copy(String),
    /// `form.submit()` of a POST form.
    Submit {
        url: Url,
        body: String,
    },
    /// The address changed without a load: a new entry in the history, or with
    /// `replace` another address for the current one.
    History { url: Url, key: u32, replace: bool },
    /// `history.go(n)`.
    Go(i32),
    /// Something for the `WebSocket` that scripts know as `id`.
    Socket { id: u32, command: SocketCommand },
    /// Something for the `RTCPeerConnection` that scripts know as `id`: an
    /// order in JSON and the bytes of a message.
    Peer { id: u32, command: String, data: Vec<u8> },
    /// `cors` marks another origin, which has to allow the answer to be read.
    Fetch { id: u32, url: Url, method: String, body: Vec<u8>, headers: Vec<(String, String)>, cors: bool },
}

#[derive(Debug, PartialEq)]
pub enum SocketCommand {
    Open { url: Url, protocols: Vec<String> },
    Text(String),
    Binary(Vec<u8>),
    Close { code: u16, reason: String },
}

/// What happened to a `WebSocket`.
pub enum SocketEvent {
    Open { protocol: String },
    Text(String),
    Binary(Vec<u8>),
    Error,
    Closed { code: u16, reason: String },
}

/// What the user's settings change for scripts.
#[derive(Clone, Default)]
pub struct Options {
    pub user_agent: String,
    /// `en-US` or `es-ES`.
    pub language: String,
    /// Global names that scripts do not get.
    pub disabled: std::collections::BTreeSet<String>,
}

#[derive(Default)]
struct Handles {
    ids: Vec<NodeId>,
    known: HashMap<NodeId, u32>,
}

impl Handles {
    fn of(&mut self, id: NodeId) -> u32 {
        *self.known.entry(id).or_insert_with(|| {
            self.ids.push(id);
            (self.ids.len() - 1) as u32
        })
    }
}

#[derive(Clone)]
struct Host {
    doc: Rc<RefCell<BaseDocument>>,
    handles: Rc<RefCell<Handles>>,
}

impl Host {
    /// Runs `f` on the document. Never panics if it is already borrowed.
    fn with<T: Default>(&self, f: impl FnOnce(&mut BaseDocument, &mut Handles) -> T) -> T {
        match (self.doc.try_borrow_mut(), self.handles.try_borrow_mut()) {
            (Ok(mut doc), Ok(mut handles)) => f(&mut doc, &mut handles),
            _ => T::default(),
        }
    }

    /// Like `with`, for a handle that must still name a node.
    fn node<T: Default>(&self, handle: u32, f: impl FnOnce(&mut BaseDocument, &mut Handles, NodeId) -> T) -> T {
        self.with(|doc, handles| match handles.ids.get(handle as usize).copied() {
            Some(id) if doc.get_node(id).is_some() => f(doc, handles, id),
            _ => T::default(),
        })
    }
}

/// The code around the `eval_script:line:column` of a stack trace.
fn source_near(code: &str, error: &str) -> Option<String> {
    let place = error.split("eval_script:").nth(1)?;
    let mut numbers = place.split(|c: char| !c.is_ascii_digit());
    let line: usize = numbers.next()?.parse().ok()?;
    let column: usize = numbers.next()?.parse().ok()?;
    let text = code.lines().nth(line.checked_sub(1)?)?;
    Some(text.chars().skip(column.saturating_sub(40)).take(100).collect())
}

/// SVG attribute names keep their case (`viewBox`); HTML ones are lowercase.
fn element_attr_name(doc: &BaseDocument, id: NodeId, name: &str) -> QualName {
    let svg = doc.get_node(id).and_then(|x| x.element_data()).is_some_and(|x| x.name.ns == ns!(svg));
    if svg { QualName::new(None, ns!(), LocalName::from(name)) } else { attr_name(name) }
}

fn clone_node(doc: &mut BaseDocument, id: NodeId, deep: bool) -> NodeId {
    let copy = doc.deep_clone_node(id);
    if !deep {
        doc.mutate().remove_and_drop_all_children(copy);
    }
    clone_templates(doc, id, copy, deep);
    copy
}

/// Each copied `<template>` needs contents of its own.
fn clone_templates(doc: &mut BaseDocument, from: NodeId, to: NodeId, deep: bool) {
    let contents = doc.mutate().try_template_contents(from);
    if let Some(contents) = contents {
        if let Some(element) = doc.get_node_mut(to).and_then(|x| x.element_data_mut()) {
            element.template_contents = None;
        }
        let fresh = doc.mutate().template_contents(to);
        if deep {
            let children = doc.get_node(contents).map(|x| x.children.clone()).unwrap_or_default();
            for child in children {
                let copy = clone_node(doc, child, true);
                doc.mutate().append_children(fresh, &[copy]);
            }
        }
    }
    if deep {
        let pairs: Vec<(NodeId, NodeId)> = match (doc.get_node(from), doc.get_node(to)) {
            (Some(a), Some(b)) => a.children.iter().copied().zip(b.children.iter().copied()).collect(),
            _ => Vec::new(),
        };
        for (a, b) in pairs {
            clone_templates(doc, a, b, true);
        }
    }
}

fn attr_name(name: &str) -> QualName {
    QualName::new(None, ns!(), LocalName::from(name.to_ascii_lowercase()))
}

fn log_worker(url: &Url) {
    crate::log(&format!("worker {url}"));
}

/// The `<script type="importmap">` of a page.
fn import_map(doc: &BaseDocument, url: &Url) -> ImportMap {
    let mut map = ImportMap::default();
    for id in doc.query_selector_all("script[type=importmap]").unwrap_or_default() {
        let Some(node) = doc.get_node(id) else { continue };
        if let Err(error) = map.add(&node.text_content(), url) {
            crate::log(&format!("[js error] import map: {error}"));
        }
    }
    map
}

pub struct Engine {
    dialogs: Rc<RefCell<Option<Dialogs>>>,
    cookies: Rc<RefCell<Option<Cookies>>>,
    context: Context,
    workers: RefCell<BTreeMap<u32, Worker>>,
    /// What workers send, and what has arrived but not been handled.
    inbox: (Sender<FromWorker>, Receiver<FromWorker>),
    arrived: RefCell<VecDeque<FromWorker>>,
    /// Until when an answer of a worker is expected soon.
    busy: Cell<Instant>,
    /// In a worker: the way back to the page.
    outbox: Option<Sender<FromWorker>>,
    options: RefCell<Options>,
    queue: Rc<RefCell<VecDeque<WorkerOp>>>,
    last_worker: Rc<Cell<u32>>,
    storage: Rc<RefCell<Storage>>,
    _runtime: Runtime,
    deadline: Rc<Cell<Instant>>,
    actions: Rc<RefCell<Vec<Action>>>,
    host: Host,
    modules: Rc<Sources>,
    /// The `<script>` element being run, for `document.currentScript`.
    current: Rc<Cell<Option<u32>>>,
    /// `play()`, `pause()` and the like, until the browser takes them.
    media: Rc<RefCell<Vec<(NodeId, String, f64)>>>,
    /// What `MediaSource` objects were given, until the browser takes it.
    streamed: Rc<RefCell<Vec<Streamed>>>,
    /// Images whose `load` has been fired, with the address each had.
    images: RefCell<HashSet<(NodeId, String)>>,
}

/// One call on a `MediaSource` or one of its buffers.
pub struct Streamed {
    pub source: u32,
    pub track: u32,
    pub command: String,
    pub data: Vec<u8>,
    pub a: f64,
    pub b: f64,
}

/// The pixel size of an image element, once it has loaded.
fn image_size(doc: &BaseDocument, id: NodeId) -> Option<(f64, f64)> {
    match doc.get_node(id)?.element_data()?.image_data()? {
        ImageData::Raster(image) => Some((image.width as f64, image.height as f64)),
        _ => None,
    }
}

/// Gives `value` the oddity of `document.all`: it is falsy, `== undefined`
/// and of type "undefined", yet `!== undefined`. Scripts compare against it, and
/// with plain `undefined` there every missing value would equal it.
fn html_dda<'js>(ctx: Ctx<'js>, value: rquickjs::Object<'js>) {
    // SAFETY: both belong to this live context, and only a flag is set.
    unsafe { rquickjs::qjs::JS_SetIsHTMLDDA(ctx.as_raw().as_ptr(), value.as_raw()) }
}

impl Engine {
    pub fn new(doc: Rc<RefCell<BaseDocument>>, url: &Url) -> rquickjs::Result<Self> {
        Self::build(doc, url, None, Arc::default())
    }

    /// The engine of a worker, with its script already run.
    pub(crate) fn for_worker(
        doc: Rc<RefCell<BaseDocument>>,
        start: &worker::Start,
        out: Sender<FromWorker>,
        stop: Arc<AtomicBool>,
    ) -> rquickjs::Result<Self> {
        let mut engine = Self::build(doc, &start.url, Some(start.id), stop)?;
        engine.outbox = Some(out);
        if let Some(fetch) = &start.fetch {
            engine.set_fetch(fetch.clone());
        }
        engine.context.with(|ctx| {
            ctx.globals()
                .get::<_, Function>("__enterWorker")?
                .call::<_, ()>((start.id * WORKER_IDS, start.name.as_str()))
        })?;
        engine.configure(&start.options);
        engine.turn::<()>(start.url.as_str(), |ctx| {
            if start.module {
                modules::run(ctx, start.url.as_str(), start.code.clone())
            } else {
                eval_classic(ctx, start.url.as_str(), &start.code)
            }
        });
        Ok(engine)
    }

    fn build(
        doc: Rc<RefCell<BaseDocument>>,
        url: &Url,
        worker: Option<u32>,
        stop: Arc<AtomicBool>,
    ) -> rquickjs::Result<Self> {
        let runtime = Runtime::new()?;
        runtime.set_memory_limit(memory_limit());
        runtime.set_max_stack_size(2 * 1024 * 1024);
        let deadline = Rc::new(Cell::new(Instant::now() + TURN));
        let limit = deadline.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || {
            Instant::now() > limit.get() || stop.load(Ordering::Relaxed)
        })));
        let modules = Rc::new(Sources {
            page: url.clone(),
            map: RefCell::new(import_map(&doc.borrow(), url)),
            known: Default::default(),
            fetch: Default::default(),
            csp: Default::default(),
            deadline: deadline.clone(),
        });
        runtime.set_loader(Modules(modules.clone()), Modules(modules.clone()));
        let context = Context::full(&runtime)?;
        let engine = Engine {
            dialogs: Rc::default(),
            cookies: Rc::default(),
            context,
            workers: Default::default(),
            inbox: channel(),
            arrived: Default::default(),
            busy: Cell::new(Instant::now()),
            outbox: None,
            options: Default::default(),
            queue: Default::default(),
            last_worker: Default::default(),
            storage: Default::default(),
            _runtime: runtime,
            deadline,
            actions: Rc::default(),
            host: Host { doc, handles: Rc::default() },
            modules,
            current: Rc::default(),
            images: Default::default(),
            media: Default::default(),
            streamed: Default::default(),
        };
        engine.context.with(|ctx| {
            // "Exception generated by QuickJS" alone says nothing: log which.
            engine.install(&ctx, url, worker).inspect_err(|_| crate::log(&format!("[js error] {:?}", ctx.catch())))
        })?;
        Ok(engine)
    }

    /// `worker` is set for the context of a worker, whose script is at `url`.
    fn install(&self, ctx: &Ctx<'_>, url: &Url, worker: Option<u32>) -> rquickjs::Result<()> {
        let globals = ctx.globals();
        macro_rules! native {
            ($name:literal, $f:expr) => {
                globals.set($name, Function::new(ctx.clone(), $f)?)?
            };
        }
        native!("__htmlDda", html_dda);
        native!("__xpathSource", || XPATH);
        let streamed = self.streamed.clone();
        native!("__mse", move |source: u32, track: u32, command: String, data: rquickjs::TypedArray<'_, u8>, a: f64, b: f64| {
            // SAFETY: copied at once, before any script can touch the buffer.
            let data = unsafe { data.as_bytes() }.map(<[u8]>::to_vec).unwrap_or_default();
            streamed.borrow_mut().push(Streamed { source, track, command, data, a, b });
        });
        let h = self.host.clone();
        let commands = self.media.clone();
        native!("__media", move |node: u32, command: String, value: f64| {
            h.node(node, |_, _, id| commands.borrow_mut().push((id, command, value)));
        });
        let h = self.host.clone();
        native!("__computed", move |node: u32, name: String| -> Option<String> {
            h.node(node, |d, _, id| {
                d.flush_layout();
                d.get_node(id).and_then(|n| n.computed_style_value(&name))
            })
        });
        let h = self.host.clone();
        native!("__imageSize", move |node: u32| -> Vec<f64> {
            h.node(node, |d, _, id| image_size(d, id).map(|(w, h)| vec![w, h]).unwrap_or_default())
        });
        let h = self.host.clone();
        native!("__root", move || h.with(|d, n| n.of(d.root_element().id)));
        let h = self.host.clone();
        native!("__document", move || h.with(|d, n| n.of(d.root_node().id)));
        let h = self.host.clone();
        native!("__query", move |root: u32, selector: String| -> Vec<u32> {
            h.node(root, |d, n, id| {
                let found = d.query_selector_all_in(id, &selector).unwrap_or_default();
                found.into_iter().map(|node| n.of(node)).collect()
            })
        });
        let h = self.host.clone();
        native!("__matches", move |node: u32, selector: String| -> bool {
            // This element only: searching the tree for it costs the whole tree.
            h.node(node, |d, _, id| d.matches_selector(id, &selector).unwrap_or(false))
        });
        let h = self.host.clone();
        native!("__queryOne", move |root: u32, selector: String| -> Option<u32> {
            h.node(root, |d, n, id| d.query_selector_in(id, &selector).ok().flatten().map(|found| n.of(found)))
        });
        let h = self.host.clone();
        native!("__create", move |tag: String, space: String| h.with(|d, n| {
            let name = match space.as_str() {
                "svg" => QualName::new(None, ns!(svg), LocalName::from(tag)),
                "math" => QualName::new(None, ns!(mathml), LocalName::from(tag)),
                _ => QualName::new(None, ns!(html), LocalName::from(tag.to_ascii_lowercase())),
            };
            n.of(d.mutate().create_element(name, Vec::new()))
        }));
        let h = self.host.clone();
        native!("__comment", move |text: String| h.with(|d, n| n.of(d.mutate().create_comment_node(&text))));
        let h = self.host.clone();
        native!("__kind", move |node: u32| -> u8 {
            h.node(node, |d, _, id| match d.get_node(id).map(|x| &x.data) {
                Some(NodeData::Element(_)) => 1,
                Some(NodeData::Comment { .. }) => 8,
                _ => 3,
            })
        });
        let h = self.host.clone();
        native!("__namespace", move |node: u32| -> String {
            h.node(node, |d, _, id| {
                d.get_node(id).and_then(|x| x.element_data()).map(|x| x.name.ns.to_string()).unwrap_or_default()
            })
        });
        let h = self.host.clone();
        native!("__attrNames", move |node: u32| -> Vec<String> {
            h.node(node, |d, _, id| {
                let element = d.get_node(id).and_then(|x| x.element_data());
                element.map(|e| e.attrs().iter().map(|a| a.name.local.to_string()).collect()).unwrap_or_default()
            })
        });
        let h = self.host.clone();
        native!("__child", move |node: u32, index: i32| -> Option<u32> {
            h.node(node, |d, n, id| {
                let children = &d.get_node(id)?.children;
                let child = if index < 0 { children.last() } else { children.get(index as usize) };
                child.copied().map(|c| n.of(c))
            })
        });
        let h = self.host.clone();
        native!("__sibling", move |node: u32, step: i32| -> Option<u32> {
            h.node(node, |d, n, id| {
                let parent = d.get_node(id)?.parent?;
                let siblings = &d.get_node(parent)?.children;
                let index = siblings.iter().position(|&s| s == id)? as i64 + i64::from(step);
                let found = siblings.get(usize::try_from(index).ok()?).copied()?;
                Some(n.of(found))
            })
        });
        let h = self.host.clone();
        native!("__connected", move |node: u32| -> bool {
            h.node(node, |d, _, id| {
                let root = d.root_element().id;
                if id == d.root_node().id {
                    return true;
                }
                let mut at = Some(id);
                while let Some(current) = at {
                    if current == root {
                        return true;
                    }
                    at = d.get_node(current).and_then(|x| x.parent);
                }
                false
            })
        });
        let h = self.host.clone();
        native!("__clone", move |node: u32, deep: bool| -> Option<u32> {
            h.node(node, |d, n, id| Some(n.of(clone_node(d, id, deep))))
        });
        let h = self.host.clone();
        native!("__rect", move |node: u32| -> Vec<f64> {
            h.node(node, |d, _, id| {
                d.flush_layout();
                let rect = d.get_client_bounding_rect(id);
                rect.map(|r| vec![r.x, r.y, r.width, r.height]).unwrap_or_default()
            })
        });
        let h = self.host.clone();
        native!("__viewport", move || -> Vec<f64> {
            h.with(|d, _| {
                let viewport = d.viewport();
                let scale = viewport.scale_f64();
                vec![f64::from(viewport.window_size.0) / scale, f64::from(viewport.window_size.1) / scale]
            })
        });
        let h = self.host.clone();
        native!("__checked", move |node: u32| -> Option<bool> {
            h.node(node, |d, _, id| d.get_node(id)?.element_data()?.checkbox_input_checked())
        });
        let h = self.host.clone();
        native!("__setChecked", move |node: u32, checked: bool| {
            h.node(node, |d, _, id| {
                let name = attr_name("checked");
                if d.get_node(id).and_then(|x| x.element_data()).is_some_and(|x| x.checkbox_input_checked().is_some()) {
                    d.mutate().set_attribute(id, name, if checked { "true" } else { "false" })
                } else if checked {
                    d.mutate().set_attribute(id, name, "")
                } else {
                    d.mutate().clear_attribute(id, name)
                }
            })
        });
        let h = self.host.clone();
        native!("__setValue", move |node: u32, value: String| {
            h.node(node, |d, _, id| d.mutate().set_attribute(id, attr_name("value"), &value))
        });
        let h = self.host.clone();
        native!("__text", move |text: String| h.with(|d, n| n.of(d.create_text_node(&text))));
        let h = self.host.clone();
        native!("__tag", move |node: u32| -> Option<String> {
            h.node(node, |d, _, id| {
                d.get_node(id)?.element_data().map(|e| e.name.local.to_string())
            })
        });
        let h = self.host.clone();
        native!("__parent", move |node: u32| -> Option<u32> {
            h.node(node, |d, n, id| {
                let parent = d.get_node(id)?.parent?;
                // The parent of <html> is the document, which is not an element.
                let element = d.get_node(parent)?.element_data()?;
                (&*element.name.local != "kyanite-fragment" || parent != id).then(|| n.of(parent))
            })
        });
        let h = self.host.clone();
        native!("__children", move |node: u32| -> Vec<u32> {
            h.node(node, |d, n, id| {
                let children = d.get_node(id).map(|x| x.children.clone()).unwrap_or_default();
                children.iter().map(|&c| n.of(c)).collect()
            })
        });
        let h = self.host.clone();
        native!("__getAttr", move |node: u32, name: String| -> Option<String> {
            h.node(node, |d, _, id| {
                let element = d.get_node(id)?.element_data()?;
                let name = name.to_ascii_lowercase();
                // SVG attributes are case sensitive (viewBox), HTML ones are not.
                let attrs = element.attrs();
                let found = attrs.iter().find(|a| a.name.local.as_bytes().eq_ignore_ascii_case(name.as_bytes()));
                found.map(|a| a.value.to_string())
            })
        });
        let h = self.host.clone();
        native!("__setAttr", move |node: u32, name: String, value: String| {
            h.node(node, |d, _, id| {
                let name = element_attr_name(d, id, &name);
                d.mutate().set_attribute(id, name, &value)
            })
        });
        let h = self.host.clone();
        native!("__removeAttr", move |node: u32, name: String| {
            h.node(node, |d, _, id| {
                let name = element_attr_name(d, id, &name);
                d.mutate().clear_attribute(id, name)
            })
        });
        let h = self.host.clone();
        native!("__getText", move |node: u32| -> String {
            h.node(node, |d, _, id| match d.get_node(id) {
                Some(x) => match &x.data {
                    NodeData::Comment { contents } => contents.clone(),
                    _ => x.text_content(),
                },
                None => String::new(),
            })
        });
        let h = self.host.clone();
        native!("__setText", move |node: u32, text: String| {
            h.node(node, |d, _, id| {
                if d.get_node(id).is_some_and(|x| matches!(x.data, NodeData::Text(_) | NodeData::Comment { .. })) {
                    return d.mutate().set_node_text(id, &text);
                }
                let children = d.get_node(id).map(|x| x.children.clone()).unwrap_or_default();
                let child = d.create_text_node(&text);
                let mut m = d.mutate();
                for c in children.iter() {
                    m.remove_node(*c);
                }
                if !text.is_empty() {
                    m.append_children(id, &[child]);
                }
            })
        });
        let h = self.host.clone();
        native!("__template", move |node: u32| -> Option<u32> {
            h.node(node, |d, n, id| Some(n.of(d.mutate().template_contents(id))))
        });
        let h = self.host.clone();
        native!("__getHtml", move |node: u32| -> String {
            h.node(node, |d, _, id| {
                let id = d.mutate().try_template_contents(id).unwrap_or(id);
                let children = d.get_node(id).map(|x| x.children.clone()).unwrap_or_default();
                children.iter().filter_map(|&c| d.get_node(c)).map(|c| c.outer_html()).collect()
            })
        });
        let h = self.host.clone();
        native!("__setHtml", move |node: u32, html: String| {
            h.node(node, |d, _, id| {
                // Detach the old children instead of letting Blitz free them: an
                // event in flight or a script may still refer to them, and Blitz
                // panics on a freed node.
                // A template keeps its markup apart, in `content`, even when
                // nothing has asked for it yet.
                let template = d
                    .get_node(id)
                    .and_then(|x| x.element_data())
                    .is_some_and(|e| &*e.name.local == "template");
                let into = template.then(|| d.mutate().template_contents(id));
                let old = d.get_node(into.unwrap_or(id)).map(|x| x.children.clone()).unwrap_or_default();
                let mut m = d.mutate();
                for child in old {
                    m.remove_node(child);
                }
                m.set_inner_html(id, &html);
                drop(m);
                // The parser fills the element itself: hand that to the contents.
                if let Some(into) = into {
                    let parsed = d.get_node(id).map(|x| x.children.clone()).unwrap_or_default();
                    let mut m = d.mutate();
                    for child in parsed {
                        m.remove_node(child);
                        m.append_children(into, &[child]);
                    }
                }
            })
        });
        let h = self.host.clone();
        native!("__insert", move |parent: u32, child: u32, before: Option<u32>| {
            h.node(parent, |d, n, parent| {
                let Some(&child) = n.ids.get(child as usize) else { return };
                // A node cannot contain itself.
                let mut at = Some(parent);
                while let Some(id) = at {
                    if id == child {
                        return;
                    }
                    at = d.get_node(id).and_then(|x| x.parent);
                }
                if d.get_node(child).is_none() {
                    return;
                }
                let mut anchor = before
                    .and_then(|b| n.ids.get(b as usize).copied())
                    .filter(|&b| d.get_node(b).is_some_and(|x| x.parent == Some(parent)));
                // Before itself: that is before what follows it.
                if anchor == Some(child) {
                    let siblings = d.get_node(parent).map(|x| x.children.clone()).unwrap_or_default();
                    anchor = siblings.iter().skip_while(|&&s| s != child).nth(1).copied();
                }
                let mut m = d.mutate();
                m.remove_node(child);
                match anchor {
                    Some(anchor) => m.insert_nodes_before(anchor, &[child]),
                    None => m.append_children(parent, &[child]),
                }
            })
        });
        let h = self.host.clone();
        native!("__remove", move |node: u32| {
            h.node(node, |d, _, id| d.mutate().remove_node(id))
        });
        let h = self.host.clone();
        native!("__value", move |node: u32| -> Option<String> {
            h.node(node, |d, _, id| {
                let element = d.get_node(id)?.element_data()?;
                element.text_input_data().map(|t| t.editor.raw_text().to_string())
            })
        });
        native!("__url", |input: String, base: Option<String>| -> Option<Vec<String>> {
            let url = match base {
                Some(base) => Url::parse(&base).ok()?.join(&input).ok()?,
                None => Url::parse(&input).ok()?,
            };
            let part = |p: Option<&str>, mark: &str| {
                p.filter(|p| !p.is_empty()).map(|p| format!("{mark}{p}")).unwrap_or_default()
            };
            Some(vec![
                url.as_str().to_owned(),
                format!("{}:", url.scheme()),
                url.host_str().unwrap_or("").to_owned(),
                url.port().map(|p| p.to_string()).unwrap_or_default(),
                url.path().to_owned(),
                part(url.query(), "?"),
                part(url.fragment(), "#"),
                url.origin().ascii_serialization(),
            ])
        });
        let h = self.host.clone();
        native!("__outer", move |node: u32| -> String {
            h.node(node, |d, _, id| d.get_node(id).map(|x| x.outer_html()).unwrap_or_default())
        });
        native!("__log", |level: String, text: String| crate::log(&format!("[js {level}] {text}")));
        let (actions, base) = (self.actions.clone(), url.clone());
        native!("__navigate", move |to: String| {
            if let Ok(url) = base.join(&to)
                && matches!(url.scheme(), "http" | "https")
            {
                actions.borrow_mut().push(Action::Navigate(url));
            }
        });
        let (actions, origin) = (self.actions.clone(), url.origin());
        native!("__history", move |to: String, key: u32, replace: bool| {
            // Never an address of another site: it is what the address bar shows.
            if let Ok(url) = Url::parse(&to)
                && url.origin() == origin
                && matches!(url.scheme(), "http" | "https")
            {
                actions.borrow_mut().push(Action::History { url, key, replace });
            }
        });
        let (actions, base) = (self.actions.clone(), url.clone());
        native!("__submit", move |to: String, body: String| {
            if let Ok(url) = base.join(&to)
                && matches!(url.scheme(), "http" | "https")
            {
                actions.borrow_mut().push(Action::Submit { url, body });
            }
        });
        let actions = self.actions.clone();
        native!("__copy", move |text: String| actions.borrow_mut().push(Action::Copy(text)));
        let (dialogs, deadline) = (self.dialogs.clone(), self.deadline.clone());
        native!("__dialog", move |kind: u8, message: String, value: String| -> Option<String> {
            let kind = match kind {
                0 => DialogKind::Alert,
                1 => DialogKind::Confirm,
                _ => DialogKind::Prompt,
            };
            let ask = dialogs.borrow().clone();
            let answer = ask.and_then(|ask| ask(kind, &message, &value));
            // The time the user took does not count against the script.
            deadline.set(Instant::now() + TURN);
            answer
        });
        let cookies = self.cookies.clone();
        native!("__cookieGet", move || -> Option<String> { cookies.borrow().as_ref().map(|c| (c.read)()) });
        let cookies = self.cookies.clone();
        native!("__cookieSet", move |text: String| -> bool {
            cookies.borrow().as_ref().map(|c| (c.write)(&text)).is_some()
        });
        let h = self.host.clone();
        native!("__dark", move || -> bool {
            h.with(|d, _| matches!(d.viewport().color_scheme, blitz_traits::shell::ColorScheme::Dark))
        });
        let actions = self.actions.clone();
        native!("__go", move |n: i32| actions.borrow_mut().push(Action::Go(n)));
        let (actions, base) = (self.actions.clone(), url.clone());
        native!("__request", move |id: u32,
                                   to: String,
                                   method: String,
                                   body: TypedArray<'_, u8>,
                                   headers: Vec<Vec<String>>|
              -> bool {
            let Ok(url) = base.join(&to) else { return false };
            let cors = url.origin() != base.origin();
            let headers: Vec<(String, String)> = headers
                .into_iter()
                .filter_map(|pair| Some((pair.first()?.clone(), pair.get(1)?.clone())))
                .collect();
            // Without preflight requests, other origins only get what a plain
            // form could already send.
            let simple = matches!(method.as_str(), "GET" | "HEAD" | "POST")
                && headers.iter().all(|(name, value)| match name.as_str() {
                    "accept" | "accept-language" | "content-language" => true,
                    "content-type" => ["application/x-www-form-urlencoded", "multipart/form-data", "text/plain"]
                        .iter()
                        .any(|t| value.starts_with(t)),
                    _ => false,
                });
            if !matches!(url.scheme(), "http" | "https" | "data") || (cors && url.scheme() != "data" && !simple) {
                return false;
            }
            // SAFETY: copied at once, no script runs while the slice lives.
            #[allow(unsafe_code)]
            let body = unsafe { body.as_bytes() }.unwrap_or_default().to_vec();
            actions.borrow_mut().push(Action::Fetch { id, url, method, body, headers, cors });
            true
        });
        let sources = self.modules.clone();
        native!("__cspHandler", move |code: String| -> bool { sources.csp.borrow().allows_handler(&code) });
        let current = self.current.clone();
        native!("__currentScript", move || -> Option<u32> { current.get() });
        let base = url.clone();
        native!("__base", move || -> String { base.as_str().to_owned() });
        let (sources, current) = (self.modules.clone(), self.current.clone());
        globals.set(
            "__runScript",
            Function::new(ctx.clone(), move |ctx: Ctx<'_>,
                                            node: u32,
                                            src: Option<String>,
                                            text: String,
                                            module: bool,
                                            nonce: Option<String>| {
                let base = &sources.page;
                let allowed = {
                    let csp = sources.csp.borrow();
                    match &src {
                        Some(src) => base.join(src).is_ok_and(|url| csp.allows_script(&url, nonce.as_deref(), false)),
                        None => csp.allows_inline(nonce.as_deref(), &text),
                    }
                };
                if !allowed {
                    let what = src.as_deref().unwrap_or("inline script");
                    let why = format!("{what}: blocked by the page's Content-Security-Policy");
                    return Err(rquickjs::Exception::throw_message(&ctx, &why));
                }
                let (address, code) = match src {
                    Some(src) => {
                        let address = base.join(&src).map(String::from).unwrap_or(src);
                        match sources.get(&address) {
                            Ok(code) => (address, code),
                            Err(e) => return Err(rquickjs::Exception::throw_message(&ctx, &format!("{address}: {e}"))),
                        }
                    }
                    None => (format!("{base}#script-{node}"), text),
                };
                if module {
                    return modules::run(&ctx, &address, code);
                }
                let before = current.replace(Some(node));
                let result = eval_classic(&ctx, &address, &code);
                current.set(before);
                result
            })?,
        )?;
        globals.set("__crypto", Function::new(ctx.clone(), crate::crypto::native)?)?;
        globals.set("__compress", Function::new(ctx.clone(), crate::compress::native)?)?;
        native!("__utf8Encode", utf8_encode);
        native!("__utf8Decode", |bytes: TypedArray<'_, u8>| {
            // SAFETY: copied at once, no script runs while the slice lives.
            #[allow(unsafe_code)]
            let bytes = unsafe { bytes.as_bytes() }.unwrap_or_default();
            String::from_utf8_lossy(bytes).into_owned()
        });
        let s = self.storage.clone();
        native!("__storeGet", move |area: u8, key: String| -> Option<String> {
            s.borrow().area(area).borrow().get(&key).cloned()
        });
        let s = self.storage.clone();
        native!("__storeSet", move |area: u8, key: String, value: String| -> bool {
            let storage = s.borrow();
            let mut entries = storage.area(area).borrow_mut();
            let used: usize = entries.iter().filter(|(k, _)| **k != key).map(|(k, v)| k.len() + v.len()).sum();
            let fits = used + key.len() + value.len() <= QUOTA;
            if fits {
                entries.insert(key, value);
            }
            fits
        });
        let s = self.storage.clone();
        native!("__storeRemove", move |area: u8, key: String| {
            s.borrow().area(area).borrow_mut().remove(&key);
        });
        let s = self.storage.clone();
        native!("__storeClear", move |area: u8| s.borrow().area(area).borrow_mut().clear());
        let s = self.storage.clone();
        native!("__storeKeys", move |area: u8| -> Vec<String> {
            s.borrow().area(area).borrow().keys().cloned().collect()
        });
        let (queue, last, base) = (self.queue.clone(), self.last_worker.clone(), url.clone());
        let sources = self.modules.clone();
        native!("__workerStart", move |src: String, module: bool, name: String| -> u32 {
            // Workers only run code of their own site.
            let Some(url) = base.join(&src).ok().filter(|u| u.origin() == base.origin()) else { return 0 };
            if !sources.csp.borrow().allows(Kind::Worker, &url) {
                return 0;
            }
            last.set(last.get() + 1);
            queue.borrow_mut().push_back(WorkerOp::Start { id: last.get(), url, module, name });
            last.get()
        });
        let queue = self.queue.clone();
        native!("__workerSend", move |id: u32, data: String| {
            queue.borrow_mut().push_back(WorkerOp::ToWorker { id, data });
        });
        let queue = self.queue.clone();
        native!("__workerStop", move |id: u32| queue.borrow_mut().push_back(WorkerOp::Stop { id }));
        if let Some(id) = worker {
            let queue = self.queue.clone();
            native!("__workerOut", move |data: String| {
                queue.borrow_mut().push_back(WorkerOp::ToPage { id, data });
            });
        }
        crate::wasm::install(ctx, self.deadline.clone())?;
        let (actions, secure) = (self.actions.clone(), url.scheme() == "https");
        native!("__wsOpen", move |id: u32, to: String, protocols: Vec<String>| {
            let command = match Url::parse(&to) {
                // A secure page only talks securely, except to this machine.
                Ok(url)
                    if url.scheme() == "wss"
                        || url.scheme() == "ws" && (!secure || matches!(url.host_str(), Some("127.0.0.1" | "localhost"))) =>
                {
                    SocketCommand::Open { url, protocols }
                }
                _ => SocketCommand::Close { code: 1006, reason: String::new() },
            };
            actions.borrow_mut().push(Action::Socket { id, command });
        });
        let actions = self.actions.clone();
        native!("__wsSend", move |id: u32, data: String, binary: bool| {
            let command = if binary {
                let Some(bytes) = crate::base64::decode(&data) else { return };
                SocketCommand::Binary(bytes)
            } else {
                SocketCommand::Text(data)
            };
            actions.borrow_mut().push(Action::Socket { id, command });
        });
        let actions = self.actions.clone();
        native!("__rtc", move |id: u32, command: String, data: String, binary: bool| {
            let data = if binary { crate::base64::decode(&data).unwrap_or_default() } else { data.into_bytes() };
            actions.borrow_mut().push(Action::Peer { id, command, data });
        });
        let actions = self.actions.clone();
        native!("__wsClose", move |id: u32, code: u16, reason: String| {
            actions.borrow_mut().push(Action::Socket { id, command: SocketCommand::Close { code, reason } });
        });
        globals.set("__href", url.as_str())?;
        if std::env::var_os("KYANITE_PERF_DOM").is_some() && kyanite_perf::on() {
            let started = Instant::now();
            native!("__perfNow", move || started.elapsed().as_secs_f64() * 1000.0);
            ctx.eval::<(), _>(DOM_TIMING)?;
        }
        ctx.eval::<(), _>(PRELUDE)?;
        ctx.eval::<(), _>(WEBAPI)?;
        ctx.eval::<(), _>(COMPAT)?;
        ctx.eval::<(), _>(INTL)?;
        Ok(())
    }

    /// Starts a turn, runs `f`, then the pending promise jobs, and delivers
    /// what was said to or by workers.
    fn turn<T: Default>(&self, label: &str, f: impl for<'js> FnOnce(&Ctx<'js>) -> rquickjs::Result<T>) -> T {
        let value = self.turn_in(&self.context, label, f);
        self.pump();
        value
    }

    fn turn_in<T: Default>(
        &self,
        context: &Context,
        label: &str,
        f: impl for<'js> FnOnce(&Ctx<'js>) -> rquickjs::Result<T>,
    ) -> T {
        let _span = kyanite_perf::span("js.turn", label);
        self.deadline.set(Instant::now() + TURN);
        context.with(|ctx| {
            let result = f(&ctx).catch(&ctx);
            // Only there with KYANITE_PERF_DOM.
            if kyanite_perf::on()
                && let Ok(stats) = ctx.eval::<String, _>("globalThis.__domStats ? __domStats() : ''")
                && stats.len() > 2
            {
                kyanite_perf::event("js.dom", label, &format!("\"calls\":{stats}"));
            }
            let value = match result {
                Ok(value) => value,
                Err(error) => {
                    crate::log(&format!("[js error] {label}: {error}"));
                    T::default()
                }
            };
            // The interrupt handler also covers promise jobs.
            // A job that throws stops the queue, so go on after it, and say
            // what it threw.
            for _ in 0..50 {
                // Out of time: what is queued waits for the next turn. Run
                // now, each job would be cut off as it started, and lost.
                if Instant::now() >= self.deadline.get() {
                    break;
                }
                let Err(job) = ctx.drain_jobs() else { break };
                let thrown = job.into_value(&ctx).map(|value| ctx.throw(value));
                match thrown.and_then(|error| Err::<(), _>(error)).catch(&ctx) {
                    Err(thrown) => crate::log(&format!("[js error] {label}, in a promise job: {thrown}")),
                    Ok(()) => crate::log(&format!("[js error] {label}: {job}")),
                }
            }
            if let Ok(Some(after)) = ctx.globals().get::<_, Option<Function>>("__afterTurn")
                && let Err(error) = after.call::<_, ()>(()).catch(&ctx)
            {
                crate::log(&format!("[js error] {label}: {error}"));
            }
            value
        })
    }

    /// Moves what workers sent to where it is handled.
    fn collect(&self) {
        let mut arrived = self.arrived.borrow_mut();
        let before = arrived.len();
        arrived.extend(self.inbox.1.try_iter());
        if arrived.len() > before {
            // More often follows soon.
            self.busy.set(self.busy.get().max(Instant::now() + Duration::from_secs(2)));
        }
    }

    fn send_to_worker(&self, id: u32, message: ToWorker) {
        if let Some(worker) = self.workers.borrow().get(&id) {
            self.busy.set(Instant::now() + Duration::from_secs(20));
            let _ = worker.to.send(message);
        }
    }

    /// Passes messages between the page and its workers.
    fn pump(&self) {
        for _ in 0..MAX_MESSAGES {
            let Some(op) = self.queue.borrow_mut().pop_front() else {
                break;
            };
            match op {
                // Workers do not start workers of their own.
                WorkerOp::Start { .. } if self.outbox.is_some() => {}
                WorkerOp::Start { id, url, module, name } => self.start_worker(id, url, module, name),
                WorkerOp::ToWorker { id, data } => self.send_to_worker(id, ToWorker::Message(data)),
                WorkerOp::ToPage { id, data } => {
                    if let Some(out) = &self.outbox {
                        let _ = out.send(FromWorker::Message { id, data });
                    }
                }
                WorkerOp::Stop { id } => {
                    self.workers.borrow_mut().remove(&id);
                }
            }
        }
        self.collect();
        for _ in 0..MAX_MESSAGES {
            let Some(news) = self.arrived.borrow_mut().pop_front() else {
                break;
            };
            match news {
                FromWorker::Message { id, data } => {
                    // Not from a worker that has been terminated.
                    if self.workers.borrow().contains_key(&id) {
                        self.turn_in::<()>(&self.context, "message of a worker", |ctx| {
                            ctx.globals().get::<_, Function>("__fromWorker")?.call((id, data))
                        });
                    }
                }
                FromWorker::Action(action) => self.actions.borrow_mut().push(action),
                FromWorker::Failed { id, error } => self.worker_failed(id, error),
            }
        }
    }

    /// In a worker: a message from the page.
    pub(crate) fn deliver(&self, data: String) {
        self.call::<_, ()>("__deliver", (data,));
    }

    fn worker_failed(&self, id: u32, error: String) {
        crate::log(&format!("[js error] worker: {error}"));
        self.turn_in::<()>(&self.context, "worker", |ctx| {
            ctx.globals().get::<_, Function>("__workerFailed")?.call((id, error))
        });
    }

    fn start_worker(&self, id: u32, url: Url, module: bool, name: String) {
        let started = self.modules.get(url.as_str()).and_then(|code| {
            log_worker(&url);
            let start = worker::Start {
                id,
                url,
                module,
                name,
                code,
                fetch: self.modules.fetch.borrow().clone(),
                options: self.options.borrow().clone(),
            };
            worker::spawn(start, self.inbox.0.clone()).map_err(|e| e.to_string())
        });
        match started {
            Ok(worker) => {
                self.workers.borrow_mut().insert(id, worker);
            }
            Err(error) => self.worker_failed(id, error),
        }
    }

    /// What scripts keep, in the hands of the browser; call before any script.
    pub fn set_storage(&self, storage: Storage) {
        *self.storage.borrow_mut() = storage;
    }

    pub fn set_dialogs(&self, dialogs: Dialogs) {
        *self.dialogs.borrow_mut() = Some(dialogs);
    }

    pub fn set_cookies(&self, cookies: Cookies) {
        *self.cookies.borrow_mut() = Some(cookies);
    }

    /// Runs a classic script; `element` is its position among the scripts.
    pub fn run_element(&self, element: Option<NodeId>, label: &str, code: &str) {
        let handle = element.map(|id| self.host.with(|_, n| n.of(id)));
        self.current.set(handle);
        if kyanite_perf::on() {
            self.report_missing(label, code);
        }
        self.run(label, code);
        self.current.set(None);
    }

    fn eval_missing(&self, api: &str) -> bool {
        self.deadline.set(Instant::now() + TURN);
        self.context.with(|ctx| {
            let probe = format!("try {{ typeof ({api}) === 'undefined' }} catch {{ true }}");
            ctx.eval::<bool, _>(probe).unwrap_or(false)
        })
    }

    /// Notes the web APIs a script mentions that this browser does not have.
    fn report_missing(&self, label: &str, code: &str) {
        for (mention, api) in WANTED {
            if code.contains(mention) && self.eval_missing(api) {
                kyanite_perf::event("api.missing", api, "");
                crate::log(&format!("[missing api] {api} (mentioned by {label})"));
            }
        }
    }

    pub fn run(&self, label: &str, code: &str) {
        self.turn(label, |ctx| {
            let result = eval_classic(ctx, label, code).catch(ctx);
            if let Err(error) = result {
                // QuickJS does not name what failed, so show the code there.
                let text = error.to_string();
                crate::log(&format!("[js error] {label}: {text}"));
                if let Some(near) = source_near(code, &text) {
                    crate::log(&format!("[js error] near: {near}"));
                }
            }
            Ok(())
        });
    }

    /// How to download scripts that are imported or added while running.
    pub fn set_fetch(&self, fetch: Fetch) {
        *self.modules.fetch.borrow_mut() = Some(fetch);
    }

    /// The page's `Content-Security-Policy`, to be set before its scripts run.
    pub fn set_policy(&self, csp: Arc<Csp>) {
        let eval = csp.allows_eval();
        *self.modules.csp.borrow_mut() = csp;
        if !eval {
            self.turn::<()>("policy", |ctx| ctx.eval(NO_EVAL));
        }
    }

    /// Sources downloaded beforehand, so that imports find them.
    pub fn provide(&self, address: &str, code: &str) {
        self.modules.known.borrow_mut().insert(address.to_owned(), code.to_owned());
    }

    /// Runs a `<script type="module">`.
    pub fn run_module(&self, address: &str, code: &str) {
        self.turn(address, |ctx| modules::run(ctx, address, code.to_owned()));
    }

    /// Calls a prelude function.
    fn call<A, T>(&self, name: &str, args: A) -> T
    where
        A: for<'js> rquickjs::function::IntoArgs<'js>,
        T: Default + for<'js> rquickjs::FromJs<'js>,
    {
        self.turn(name, |ctx| ctx.globals().get::<_, Function>(name)?.call(args))
    }

    /// Sends a DOM event along `chain` (target first). True if a script
    /// called `preventDefault`.
    pub fn dispatch(&self, chain: &[NodeId], name: &str, key: &str, bubbles: bool) -> bool {
        let handles: Vec<u32> = self.host.with(|_, n| chain.iter().map(|&id| n.of(id)).collect());
        self.call("__dispatch", (handles, name, key, bubbles))
    }

    /// Applies the user's preferences; call before running any script.
    pub fn configure(&self, options: &Options) {
        *self.options.borrow_mut() = options.clone();
        let disabled: Vec<&str> = options.disabled.iter().map(String::as_str).collect();
        self.call::<_, ()>("__configure", (options.user_agent.as_str(), options.language.as_str(), disabled));
    }

    /// The history came back to an entry that this page made.
    pub fn traverse(&self, url: &Url, key: u32) {
        self.call::<_, ()>("__traverse", (url.as_str(), key));
    }

    pub fn take_media_commands(&self) -> Vec<(NodeId, String, f64)> {
        std::mem::take(&mut *self.media.borrow_mut())
    }

    pub fn take_streamed(&self) -> Vec<Streamed> {
        std::mem::take(&mut *self.streamed.borrow_mut())
    }

    /// `ranges` is what the buffer holds, as start and end pairs.
    pub fn stream_event(&self, source: u32, track: u32, name: &str, ranges: Vec<f64>) {
        self.call::<_, ()>("__mseEvent", (source, track, name, ranges));
    }

    /// A media element moved on; `state` is position, duration, width, height.
    pub fn media_event(&self, node: NodeId, name: &str, paused: bool, state: Vec<f64>) {
        let handle = self.host.with(|_, n| n.of(node));
        self.call::<_, ()>("__mediaEvent", (handle, name, paused, state));
    }

    /// Fires `load` on the images that have arrived since the last call; lazy
    /// loaders keep a picture hidden until then. True if any had.
    pub fn images_loaded(&self) -> bool {
        let arrived: Vec<Vec<NodeId>> = {
            let Ok(doc) = self.host.doc.try_borrow() else { return false };
            let mut told = self.images.borrow_mut();
            let found = doc.query_selector_all("img[src]").unwrap_or_default();
            found
                .into_iter()
                .filter(|&id| image_size(&doc, id).is_some())
                .filter(|&id| {
                    let src = doc.get_node(id).and_then(|n| n.element_data()).and_then(|e| {
                        e.attrs().iter().find(|a| &*a.name.local == "src").map(|a| a.value.to_string())
                    });
                    told.insert((id, src.unwrap_or_default()))
                })
                .map(|id| doc.node_chain(id))
                .collect()
        };
        for chain in &arrived {
            self.dispatch(&chain[..1], "load", "", false);
        }
        !arrived.is_empty()
    }

    /// The viewport is now scrolled to here.
    pub fn scrolled(&self, x: f64, y: f64) {
        self.call::<_, ()>("__scrolled", (x, y));
    }

    /// The window changed size.
    pub fn resized(&self) {
        self.call::<_, ()>("__resized", ());
    }

    pub fn loaded(&self) {
        self.call::<_, ()>("__loaded", ());
    }

    /// Time until there is something to do.
    pub fn next_timer(&self) -> Option<Duration> {
        self.collect();
        if !self.queue.borrow().is_empty() || !self.arrived.borrow().is_empty() {
            return Some(Duration::ZERO);
        }
        let ms: f64 =
            self.turn_in(&self.context, "timers", |ctx| ctx.globals().get::<_, Function>("__nextTimer")?.call(()));
        let timer = (ms >= 0.0).then(|| Duration::from_millis(ms as u64));
        if self.workers.borrow().is_empty() {
            return timer;
        }
        // Workers cannot wake the window: look for their answers.
        let poll = Duration::from_millis(if Instant::now() < self.busy.get() { 10 } else { 200 });
        Some(timer.map_or(poll, |t| t.min(poll)))
    }

    pub fn run_timers(&self) {
        self.turn_in::<()>(&self.context, "timer", |ctx| ctx.globals().get::<_, Function>("__runTimers")?.call(()));
        self.pump();
    }

    pub fn respond(&self, id: u32, status: u16, body: &[u8], headers: &[(String, String)]) {
        let worker = id / WORKER_IDS;
        if worker != 0 && self.outbox.is_none() {
            let (body, headers) = (body.to_vec(), headers.to_vec());
            return self.send_to_worker(worker, ToWorker::Respond { id, status, body, headers });
        }
        let headers: Vec<Vec<&str>> = headers.iter().map(|(n, v)| vec![n.as_str(), v.as_str()]).collect();
        self.turn::<()>("response", |ctx| {
            let body = TypedArray::new(ctx.clone(), body)?;
            ctx.globals().get::<_, Function>("__respond")?.call((id, status, body, headers))
        });
    }

    pub fn socket(&self, id: u32, event: SocketEvent) {
        let worker = id / WORKER_IDS;
        if worker != 0 && self.outbox.is_none() {
            return self.send_to_worker(worker, ToWorker::Socket { id, event });
        }
        let (kind, data, binary, code) = match event {
            SocketEvent::Open { protocol } => ("open", protocol, false, 0),
            SocketEvent::Text(text) => ("message", text, false, 0),
            SocketEvent::Binary(bytes) => ("message", crate::base64::encode(&bytes), true, 0),
            SocketEvent::Error => ("error", String::new(), false, 0),
            SocketEvent::Closed { code, reason } => ("close", reason, false, code),
        };
        self.turn::<()>("socket", |ctx| {
            ctx.globals().get::<_, Function>("__wsEvent")?.call((id, kind, data, binary, code))
        });
    }

    /// News of an `RTCPeerConnection`. Workers have none.
    pub fn peer(&self, id: u32, news: &str, data: &[u8]) {
        let context = self.context.clone();
        self.turn_in::<()>(&context, "peer connection", |ctx| {
            ctx.globals().get::<_, Function>("__rtcEvent")?.call((id, news, crate::base64::encode(data)))
        });
        self.pump();
    }

    pub fn take_actions(&self) -> Vec<Action> {
        std::mem::take(&mut self.actions.borrow_mut())
    }
}
