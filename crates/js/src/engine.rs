//! One QuickJS runtime per page, with limits so a script cannot hang the
//! browser. Natives work on small integer handles instead of node ids.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::rc::Rc;
use std::time::{Duration, Instant};

use blitz_dom::{BaseDocument, LocalName, NodeData, NodeId, QualName, ns};
use rquickjs::context::EvalOptions;
use rquickjs::{CatchResultExt, Context, Ctx, Function, Runtime};
use url::Url;

use crate::modules::{self, Fetch, ImportMap, Modules, Sources};

const MEMORY_LIMIT: usize = 192 * 1024 * 1024;
/// Longest a single turn (script, event or timer) may run. Large bundles are
/// slow to start on a phone.
const TURN: Duration = Duration::from_secs(10);
const PRELUDE: &str = include_str!("prelude.js");
const WEBAPI: &str = include_str!("webapi.js");
const COMPAT: &str = include_str!("compat.js");
const INTL: &str = include_str!("intl.js");

/// Classic scripts are sloppy mode unless they say "use strict", but
/// `rquickjs` evaluates in strict mode by default: then `name = value` without
/// a declaration throws, and so does a write to a read-only property.
fn eval_classic(ctx: &Ctx<'_>, code: &str) -> rquickjs::Result<()> {
    let mut options = EvalOptions::default();
    options.strict = false;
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

/// Something a script asked the browser to do.
#[derive(Debug, PartialEq)]
pub enum Action {
    Navigate(Url),
    /// The address changed without a load: a new entry in the history, or with
    /// `replace` another address for the current one.
    History { url: Url, key: u32, replace: bool },
    /// `history.go(n)`.
    Go(i32),
    /// Something for the `WebSocket` that scripts know as `id`.
    Socket { id: u32, command: SocketCommand },
    /// `cors` marks another origin, which has to allow the answer to be read.
    Fetch { id: u32, url: Url, method: String, body: String, headers: Vec<(String, String)>, cors: bool },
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
#[derive(Default)]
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
    copy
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
    context: Context,
    workers: RefCell<BTreeMap<u32, Context>>,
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
}

impl Engine {
    pub fn new(doc: Rc<RefCell<BaseDocument>>, url: &Url) -> rquickjs::Result<Self> {
        let runtime = Runtime::new()?;
        runtime.set_memory_limit(MEMORY_LIMIT);
        runtime.set_max_stack_size(2 * 1024 * 1024);
        let deadline = Rc::new(Cell::new(Instant::now() + TURN));
        let limit = deadline.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() > limit.get())));
        let modules = Rc::new(Sources {
            page: url.clone(),
            map: RefCell::new(import_map(&doc.borrow(), url)),
            known: Default::default(),
            fetch: Default::default(),
            deadline: deadline.clone(),
        });
        runtime.set_loader(Modules(modules.clone()), Modules(modules.clone()));
        let context = Context::full(&runtime)?;
        let engine = Engine {
            context,
            workers: Default::default(),
            queue: Default::default(),
            last_worker: Default::default(),
            storage: Default::default(),
            _runtime: runtime,
            deadline,
            actions: Rc::default(),
            host: Host { doc, handles: Rc::default() },
            modules,
            current: Rc::default(),
        };
        engine.context.with(|ctx| engine.install(&ctx, url, None))?;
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
        let h = self.host.clone();
        native!("__root", move || h.with(|d, n| n.of(d.root_element().id)));
        let h = self.host.clone();
        native!("__query", move |root: u32, selector: String| -> Vec<u32> {
            h.node(root, |d, n, id| {
                let found = d.query_selector_all_in(id, &selector).unwrap_or_default();
                found.into_iter().map(|node| n.of(node)).collect()
            })
        });
        let h = self.host.clone();
        native!("__matches", move |node: u32, top: u32, selector: String| -> bool {
            h.node(node, |d, n, id| {
                let Some(&top) = n.ids.get(top as usize) else { return false };
                // Searching from the top of its tree also covers detached nodes.
                id == top && d.query_selector_all(&selector).unwrap_or_default().contains(&id)
                    || d.query_selector_all_in(top, &selector).unwrap_or_default().contains(&id)
            })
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
            h.node(node, |d, _, id| d.get_node(id).map(|x| x.text_content()).unwrap_or_default())
        });
        let h = self.host.clone();
        native!("__setText", move |node: u32, text: String| {
            h.node(node, |d, _, id| {
                if d.get_node(id).is_some_and(|x| matches!(x.data, NodeData::Text(_))) {
                    return d.mutate().set_node_text(id, &text);
                }
                let children = d.get_node(id).map(|x| x.children.clone()).unwrap_or_default();
                let child = d.create_text_node(&text);
                let mut m = d.mutate();
                for c in children.iter() {
                    m.remove_node(*c);
                }
                m.append_children(id, &[child]);
            })
        });
        let h = self.host.clone();
        native!("__getHtml", move |node: u32| -> String {
            h.node(node, |d, _, id| {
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
                let old = d.get_node(id).map(|x| x.children.clone()).unwrap_or_default();
                let mut m = d.mutate();
                for child in old {
                    m.remove_node(child);
                }
                m.set_inner_html(id, &html);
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
                let anchor = before
                    .and_then(|b| n.ids.get(b as usize).copied())
                    .filter(|&b| b != child && d.get_node(b).is_some_and(|x| x.parent == Some(parent)));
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
        let actions = self.actions.clone();
        native!("__go", move |n: i32| actions.borrow_mut().push(Action::Go(n)));
        let (actions, base) = (self.actions.clone(), url.clone());
        native!("__request", move |id: u32,
                                   to: String,
                                   method: String,
                                   body: String,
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
            actions.borrow_mut().push(Action::Fetch { id, url, method, body, headers, cors });
            true
        });
        let current = self.current.clone();
        native!("__currentScript", move || -> Option<u32> { current.get() });
        let base = url.clone();
        native!("__base", move || -> String { base.as_str().to_owned() });
        let (sources, current) = (self.modules.clone(), self.current.clone());
        globals.set(
            "__runScript",
            Function::new(ctx.clone(), move |ctx: Ctx<'_>, node: u32, src: Option<String>, text: String, module: bool| {
                let base = &sources.page;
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
                let result = ctx.eval::<(), _>(code);
                current.set(before);
                result
            })?,
        )?;
        globals.set("__crypto", Function::new(ctx.clone(), crate::crypto::native)?)?;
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
        native!("__workerStart", move |src: String, module: bool, name: String| -> u32 {
            // Workers only run code of their own site.
            let Some(url) = base.join(&src).ok().filter(|u| u.origin() == base.origin()) else { return 0 };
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
        native!("__wsClose", move |id: u32, code: u16, reason: String| {
            actions.borrow_mut().push(Action::Socket { id, command: SocketCommand::Close { code, reason } });
        });
        globals.set("__href", url.as_str())?;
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
        self.deadline.set(Instant::now() + TURN);
        context.with(|ctx| {
            let value = match f(&ctx).catch(&ctx) {
                Ok(value) => value,
                Err(error) => {
                    crate::log(&format!("[js error] {label}: {error}"));
                    T::default()
                }
            };
            // The interrupt handler also covers promise jobs.
            if let Err(error) = ctx.drain_jobs() {
                crate::log(&format!("[js error] {label}: {error}"));
            }
            if let Ok(Some(after)) = ctx.globals().get::<_, Option<Function>>("__afterTurn")
                && let Err(error) = after.call::<_, ()>(()).catch(&ctx)
            {
                crate::log(&format!("[js error] {label}: {error}"));
            }
            value
        })
    }

    fn worker(&self, id: u32) -> Option<Context> {
        self.workers.borrow().get(&id).cloned()
    }

    /// Workers run between the turns of the page, one at a time.
    fn pump(&self) {
        for _ in 0..MAX_MESSAGES {
            let Some(op) = self.queue.borrow_mut().pop_front() else { return };
            match op {
                WorkerOp::Start { id, url, module, name } => self.start_worker(id, &url, module, &name),
                WorkerOp::ToWorker { id, data } => {
                    if let Some(context) = self.worker(id) {
                        self.turn_in::<()>(&context, "worker message", |ctx| {
                            ctx.globals().get::<_, Function>("__deliver")?.call((data,))
                        });
                    }
                }
                WorkerOp::ToPage { id, data } => {
                    self.turn_in::<()>(&self.context, "message of a worker", |ctx| {
                        ctx.globals().get::<_, Function>("__fromWorker")?.call((id, data))
                    });
                }
                WorkerOp::Stop { id } => {
                    self.workers.borrow_mut().remove(&id);
                }
            }
        }
    }

    fn start_worker(&self, id: u32, url: &Url, module: bool, name: &str) {
        let started = self.modules.get(url.as_str()).and_then(|code| {
            let context = Context::full(&self._runtime).map_err(|e| e.to_string())?;
            context
                .with(|ctx| {
                    self.install(&ctx, url, Some(id))?;
                    ctx.globals().get::<_, Function>("__enterWorker")?.call::<_, ()>((id * WORKER_IDS, name))
                })
                .map_err(|e| e.to_string())?;
            Ok((context, code))
        });
        match started {
            Ok((context, code)) => {
                self.workers.borrow_mut().insert(id, context.clone());
                log_worker(url);
                self.turn_in::<()>(&context, url.as_str(), |ctx| {
                    if module { modules::run(ctx, url.as_str(), code) } else { eval_classic(ctx, &code) }
                });
            }
            Err(error) => {
                crate::log(&format!("[js error] worker {url}: {error}"));
                self.turn_in::<()>(&self.context, "worker", |ctx| {
                    ctx.globals().get::<_, Function>("__workerFailed")?.call((id, error))
                });
            }
        }
    }

    /// What scripts keep, in the hands of the browser; call before any script.
    pub fn set_storage(&self, storage: Storage) {
        *self.storage.borrow_mut() = storage;
    }

    /// Runs a classic script; `element` is its position among the scripts.
    pub fn run_element(&self, element: Option<NodeId>, label: &str, code: &str) {
        let handle = element.map(|id| self.host.with(|_, n| n.of(id)));
        self.current.set(handle);
        self.run(label, code);
        self.current.set(None);
    }

    pub fn run(&self, label: &str, code: &str) {
        self.turn(label, |ctx| {
            let result = eval_classic(ctx, code).catch(ctx);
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
        let disabled: Vec<&str> = options.disabled.iter().map(String::as_str).collect();
        self.call::<_, ()>("__configure", (options.user_agent.as_str(), options.language.as_str(), disabled));
    }

    /// The history came back to an entry that this page made.
    pub fn traverse(&self, url: &Url, key: u32) {
        self.call::<_, ()>("__traverse", (url.as_str(), key));
    }

    pub fn loaded(&self) {
        self.call::<_, ()>("__loaded", ());
    }

    fn contexts(&self) -> Vec<Context> {
        std::iter::once(self.context.clone()).chain(self.workers.borrow().values().cloned()).collect()
    }

    /// Time until the next timer is due.
    pub fn next_timer(&self) -> Option<Duration> {
        if !self.queue.borrow().is_empty() {
            return Some(Duration::ZERO);
        }
        let due = self.contexts().into_iter().filter_map(|context| {
            let ms: f64 = self.turn_in(&context, "timers", |ctx| {
                ctx.globals().get::<_, Function>("__nextTimer")?.call(())
            });
            (ms >= 0.0).then(|| Duration::from_millis(ms as u64))
        });
        due.min()
    }

    pub fn run_timers(&self) {
        for context in self.contexts() {
            self.turn_in::<()>(&context, "timer", |ctx| ctx.globals().get::<_, Function>("__runTimers")?.call(()));
        }
        self.pump();
    }

    pub fn respond(&self, id: u32, status: u16, body: &str, headers: &[(String, String)]) {
        let headers: Vec<Vec<&str>> = headers.iter().map(|(n, v)| vec![n.as_str(), v.as_str()]).collect();
        let context = match id / WORKER_IDS {
            0 => Some(self.context.clone()),
            worker => self.worker(worker),
        };
        if let Some(context) = context {
            self.turn_in::<()>(&context, "response", |ctx| {
                ctx.globals().get::<_, Function>("__respond")?.call((id, status, body, headers))
            });
            self.pump();
        }
    }

    pub fn socket(&self, id: u32, event: SocketEvent) {
        let (kind, data, binary, code) = match event {
            SocketEvent::Open { protocol } => ("open", protocol, false, 0),
            SocketEvent::Text(text) => ("message", text, false, 0),
            SocketEvent::Binary(bytes) => ("message", crate::base64::encode(&bytes), true, 0),
            SocketEvent::Error => ("error", String::new(), false, 0),
            SocketEvent::Closed { code, reason } => ("close", reason, false, code),
        };
        let context = match id / WORKER_IDS {
            0 => Some(self.context.clone()),
            worker => self.worker(worker),
        };
        if let Some(context) = context {
            self.turn_in::<()>(&context, "socket", |ctx| {
                ctx.globals().get::<_, Function>("__wsEvent")?.call((id, kind, data, binary, code))
            });
            self.pump();
        }
    }

    pub fn take_actions(&self) -> Vec<Action> {
        std::mem::take(&mut self.actions.borrow_mut())
    }
}
