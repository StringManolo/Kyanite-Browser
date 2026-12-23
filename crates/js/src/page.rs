//! The document of a web page: a Blitz document whose events reach scripts.

use std::cell::RefCell;
use std::rc::Rc;
use std::task::Context as TaskContext;

use blitz_dom::{BaseDocument, DocGuard, DocGuardMut, Document, EventDriver, EventHandler, NodeId};
use blitz_traits::events::{DomEvent, DomEventData, EventState, UiEvent};
use url::Url;

use crate::Engine;

/// A `<script>` in document order: external ones still have to be fetched.
#[derive(Debug, PartialEq)]
pub enum Script {
    Inline(String),
    External(Url),
}

/// Classic scripts of the document. Modules are not supported yet.
pub fn scripts(doc: &BaseDocument, base: &Url) -> Vec<Script> {
    let mut found = Vec::new();
    for id in doc.query_selector_all("script").unwrap_or_default() {
        let Some(node) = doc.get_node(id) else { continue };
        let Some(element) = node.element_data() else { continue };
        let attr = |n: &str| element.attrs().iter().find(|a| *a.name.local == *n).map(|a| a.value.to_string());
        let kind = attr("type").unwrap_or_default().to_ascii_lowercase();
        if !matches!(kind.as_str(), "" | "text/javascript" | "application/javascript") {
            continue;
        }
        match attr("src") {
            Some(src) => {
                if let Ok(url) = base.join(&src)
                    && matches!(url.scheme(), "http" | "https" | "data")
                {
                    found.push(Script::External(url));
                }
            }
            None => found.push(Script::Inline(node.text_content())),
        }
    }
    found
}

pub struct PageDocument {
    pub doc: Rc<RefCell<BaseDocument>>,
    /// Empty for pages without scripts.
    pub engine: Rc<RefCell<Option<Engine>>>,
}

struct Scripting(Rc<RefCell<Option<Engine>>>);

impl EventHandler for Scripting {
    fn handle_event(
        &mut self,
        chain: &[NodeId],
        event: &mut DomEvent,
        _doc: &mut dyn Document,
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
        let Ok(engine) = self.0.try_borrow() else { return };
        if let Some(engine) = engine.as_ref()
            && engine.dispatch(chain, name, &key, event.bubbles)
        {
            state.prevent_default();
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
        let handler = Scripting(self.engine.clone());
        EventDriver::new(self, handler).handle_ui_event(event);
    }

    fn poll(&mut self, _task: Option<TaskContext>) -> bool {
        if !self.doc.borrow().has_pending_events() {
            return false;
        }
        let handler = Scripting(self.engine.clone());
        EventDriver::new(self, handler).flush_pending_events();
        true
    }
}
