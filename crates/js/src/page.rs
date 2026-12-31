//! The document of a web page: a Blitz document whose events reach scripts.

use std::cell::RefCell;
use std::rc::Rc;
use std::task::Context as TaskContext;

use blitz_dom::{BaseDocument, DocGuard, DocGuardMut, Document, EventDriver, EventHandler, NodeId};
use blitz_traits::events::{DomEvent, DomEventData, EventState, UiEvent};
use url::Url;

use crate::Engine;

/// A `<script>` of the page: external ones still have to be fetched.
#[derive(Debug, PartialEq)]
pub struct Script {
    pub node: NodeId,
    pub source: Source,
    pub module: bool,
    /// What a `Content-Security-Policy` may ask it to carry.
    pub nonce: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum Source {
    Inline(String),
    External(Url),
}

/// The scripts in the order they have to run: the plain ones in document
/// order, then the deferred ones and the modules.
pub fn scripts(doc: &BaseDocument, base: &Url) -> Vec<Script> {
    let (mut now, mut later) = (Vec::new(), Vec::new());
    for node_id in doc.query_selector_all("script").unwrap_or_default() {
        let Some(node) = doc.get_node(node_id) else { continue };
        let Some(element) = node.element_data() else { continue };
        let attr = |n: &str| element.attrs().iter().find(|a| *a.name.local == *n).map(|a| a.value.to_string());
        let kind = attr("type").unwrap_or_default().to_ascii_lowercase();
        let module = kind == "module";
        if !module && !matches!(kind.as_str(), "" | "text/javascript" | "application/javascript") {
            continue;
        }
        // `nomodule` is the fallback for browsers without modules.
        if !module && attr("nomodule").is_some() {
            continue;
        }
        let source = match attr("src") {
            Some(src) => match base.join(&src) {
                Ok(url) if matches!(url.scheme(), "http" | "https" | "data") => Source::External(url),
                _ => continue,
            },
            None => Source::Inline(node.text_content()),
        };
        let deferred = module || (attr("defer").is_some() && matches!(source, Source::External(_)));
        let list = if deferred { &mut later } else { &mut now };
        list.push(Script { node: node_id, source, module, nonce: attr("nonce") });
    }
    now.append(&mut later);
    now
}

pub struct PageDocument {
    pub doc: Rc<RefCell<BaseDocument>>,
    /// Empty for pages without scripts.
    pub engine: Rc<RefCell<Option<Engine>>>,
    /// Videos with `controls` that were clicked; the browser plays or pauses them.
    pub media_clicks: Rc<RefCell<Vec<NodeId>>>,
}

struct Scripting(Rc<RefCell<Option<Engine>>>, Rc<RefCell<Vec<NodeId>>>);

impl EventHandler for Scripting {
    fn handle_event(
        &mut self,
        chain: &[NodeId],
        event: &mut DomEvent,
        doc: &mut dyn Document,
        state: &mut EventState,
    ) {
        let name = event.name();
        let key = match &event.data {
            DomEventData::KeyDown(k) | DomEventData::KeyUp(k) | DomEventData::KeyPress(k) => k.key.to_string(),
            _ => String::new(),
        };
        if !matches!(name, "click" | "dblclick" | "input" | "change" | "submit" | "keydown" | "keyup" | "keypress" | "mousedown" | "mouseup") {
            return;
        }
        let prevented = self.0.try_borrow().is_ok_and(|engine| {
            engine.as_ref().is_some_and(|engine| engine.dispatch(chain, name, &key, event.bubbles))
        });
        if prevented {
            state.prevent_default();
        } else if name == "keydown" && (key == "Enter" || key == " ") {
            // A focused button is pressed from the keyboard. One inside a form
            // is left alone: the engine sends forms itself.
            let doc = doc.inner();
            let attr = |id: NodeId, name: &str| {
                let element = doc.get_node(id)?.element_data()?;
                element.attrs().iter().find(|a| &*a.name.local == name).map(|a| a.value.to_string())
            };
            let tag = |id: NodeId| doc.get_node(id)?.element_data().map(|e| e.name.local.to_string());
            let pressed = chain.first().is_some_and(|&id| {
                (tag(id).as_deref() == Some("button") || attr(id, "role").as_deref() == Some("button"))
                    && !chain.iter().any(|&up| tag(up).as_deref() == Some("form"))
            });
            drop(doc);
            if pressed && let Ok(engine) = self.0.try_borrow()
                && let Some(engine) = engine.as_ref()
            {
                engine.dispatch(chain, "click", "", true);
            }
        } else if name == "click" {
            let doc = doc.inner();
            let video = chain.iter().copied().find(|&id| {
                doc.get_node(id).and_then(|n| n.element_data()).is_some_and(|e| {
                    &*e.name.local == "video" && e.attrs().iter().any(|a| &*a.name.local == "controls")
                })
            });
            self.1.borrow_mut().extend(video);
        }
    }
}

impl Document for PageDocument {
    fn inner(&self) -> DocGuard<'_> {
        DocGuard::RefCell(self.doc.borrow())
    }

    fn inner_mut(&mut self) -> DocGuardMut<'_> {
        DocGuardMut::RefCell(self.doc.borrow_mut())
    }

    fn handle_ui_event(&mut self, event: UiEvent) {
        let handler = Scripting(self.engine.clone(), self.media_clicks.clone());
        EventDriver::new(self, handler).handle_ui_event(event);
    }

    fn poll(&mut self, _task: Option<TaskContext>) -> bool {
        if !self.doc.borrow().has_pending_events() {
            return false;
        }
        let handler = Scripting(self.engine.clone(), self.media_clicks.clone());
        EventDriver::new(self, handler).flush_pending_events();
        true
    }
}
