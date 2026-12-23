//! One QuickJS runtime per page, with limits so a script cannot hang the
//! browser. Natives work on small integer handles instead of node ids.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use blitz_dom::{BaseDocument, LocalName, NodeData, NodeId, QualName, ns};
use rquickjs::{CatchResultExt, Context, Ctx, Function, Runtime};
use url::Url;

const MEMORY_LIMIT: usize = 96 * 1024 * 1024;
/// Longest a single turn (script, event or timer) may run.
const TURN: Duration = Duration::from_secs(3);
const PRELUDE: &str = include_str!("prelude.js");

/// Something a script asked the browser to do.
#[derive(Debug, PartialEq)]
pub enum Action {
    Navigate(Url),
    Fetch { id: u32, url: Url, method: String, body: String },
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

fn attr_name(name: &str) -> QualName {
    QualName::new(None, ns!(), LocalName::from(name.to_ascii_lowercase()))
}

pub struct Engine {
    context: Context,
    _runtime: Runtime,
    deadline: Rc<Cell<Instant>>,
    actions: Rc<RefCell<Vec<Action>>>,
    host: Host,
}

impl Engine {
    pub fn new(doc: Rc<RefCell<BaseDocument>>, url: &Url) -> rquickjs::Result<Self> {
        let runtime = Runtime::new()?;
        runtime.set_memory_limit(MEMORY_LIMIT);
        runtime.set_max_stack_size(512 * 1024);
        let deadline = Rc::new(Cell::new(Instant::now() + TURN));
        let limit = deadline.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() > limit.get())));
        let context = Context::full(&runtime)?;
        let engine = Engine {
            context,
            _runtime: runtime,
            deadline,
            actions: Rc::default(),
            host: Host { doc, handles: Rc::default() },
        };
        engine.context.with(|ctx| engine.install(&ctx, url))?;
        Ok(engine)
    }

    fn install(&self, ctx: &Ctx<'_>, url: &Url) -> rquickjs::Result<()> {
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
                let found = d.query_selector_all(&selector).unwrap_or_default();
                found
                    .into_iter()
                    .filter(|&node| {
                        // Only descendants of `root`; the document root sees all.
                        let mut at = d.get_node(node).and_then(|x| x.parent);
                        if id == d.root_element().id {
                            return true;
                        }
                        while let Some(p) = at {
                            if p == id {
                                return true;
                            }
                            at = d.get_node(p).and_then(|x| x.parent);
                        }
                        false
                    })
                    .map(|node| n.of(node))
                    .collect()
            })
        });
        let h = self.host.clone();
        native!("__create", move |tag: String| h.with(|d, n| {
            let name = QualName::new(None, ns!(html), LocalName::from(tag.to_ascii_lowercase()));
            n.of(d.mutate().create_element(name, Vec::new()))
        }));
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
                d.get_node(parent)?.element_data()?;
                Some(n.of(parent))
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
                element.attrs().iter().find(|a| *a.name.local == *name).map(|a| a.value.to_string())
            })
        });
        let h = self.host.clone();
        native!("__setAttr", move |node: u32, name: String, value: String| {
            h.node(node, |d, _, id| d.mutate().set_attribute(id, attr_name(&name), &value))
        });
        let h = self.host.clone();
        native!("__removeAttr", move |node: u32, name: String| {
            h.node(node, |d, _, id| d.mutate().clear_attribute(id, attr_name(&name)))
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
            h.node(node, |d, _, id| d.mutate().set_inner_html(id, &html))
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
        native!("__log", |level: String, text: String| eprintln!("[js {level}] {text}"));
        let (actions, base) = (self.actions.clone(), url.clone());
        native!("__navigate", move |to: String| {
            if let Ok(url) = base.join(&to)
                && matches!(url.scheme(), "http" | "https")
            {
                actions.borrow_mut().push(Action::Navigate(url));
            }
        });
        let (actions, base) = (self.actions.clone(), url.clone());
        native!("__request", move |id: u32, to: String, method: String, body: String| -> bool {
            // Same origin only: there is no CORS yet, and cookies are shared.
            match base.join(&to) {
                Ok(url) if url.origin() == base.origin() => {
                    actions.borrow_mut().push(Action::Fetch { id, url, method, body });
                    true
                }
                _ => false,
            }
        });
        globals.set("__href", url.as_str())?;
        ctx.eval::<(), _>(PRELUDE)?;
        Ok(())
    }

    /// Starts a turn, runs `f`, then the pending promise jobs.
    fn turn<T: Default>(&self, label: &str, f: impl for<'js> FnOnce(&Ctx<'js>) -> rquickjs::Result<T>) -> T {
        self.deadline.set(Instant::now() + TURN);
        self.context.with(|ctx| {
            let value = match f(&ctx).catch(&ctx) {
                Ok(value) => value,
                Err(error) => {
                    eprintln!("[js error] {label}: {error}");
                    T::default()
                }
            };
            // The interrupt handler also covers promise jobs.
            if let Err(error) = ctx.drain_jobs() {
                eprintln!("[js error] {label}: {error}");
            }
            value
        })
    }

    pub fn run(&self, label: &str, code: &str) {
        self.turn(label, |ctx| {
            let result = ctx.eval::<(), _>(code).catch(ctx);
            if let Err(error) = result {
                // QuickJS does not name what failed, so show the code there.
                let text = error.to_string();
                eprintln!("[js error] {label}: {text}");
                if let Some(near) = source_near(code, &text) {
                    eprintln!("[js error] near: {near}");
                }
            }
            Ok(())
        });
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

    pub fn loaded(&self) {
        self.call::<_, ()>("__loaded", ());
    }

    /// Time until the next timer is due.
    pub fn next_timer(&self) -> Option<Duration> {
        let ms: f64 = self.call("__nextTimer", ());
        (ms >= 0.0).then(|| Duration::from_millis(ms as u64))
    }

    pub fn run_timers(&self) {
        self.call::<_, ()>("__runTimers", ());
    }

    pub fn respond(&self, id: u32, status: u16, body: &str) {
        self.call::<_, ()>("__respond", (id, status, body));
    }

    pub fn take_actions(&self) -> Vec<Action> {
        std::mem::take(&mut self.actions.borrow_mut())
    }
}
