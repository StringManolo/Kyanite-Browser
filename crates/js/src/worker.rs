//! Each Web Worker runs on a thread of its own, with its own runtime, so that
//! long computations do not freeze the window.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::time::Duration;

use blitz_dom::{BaseDocument, DocumentConfig, QualName, ns};
use url::Url;

use crate::engine::{Action, Engine, Options, SocketEvent};
use crate::modules::Fetch;

pub(crate) enum ToWorker {
    Message(String),
    Respond { id: u32, status: u16, body: Vec<u8>, headers: Vec<(String, String)> },
    Socket { id: u32, event: SocketEvent },
}

pub(crate) enum FromWorker {
    Message { id: u32, data: String },
    Action(Action),
    Failed { id: u32, error: String },
}

pub(crate) struct Worker {
    pub to: Sender<ToWorker>,
    stop: Arc<AtomicBool>,
}

impl Drop for Worker {
    /// Also interrupts a script that is still running.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

pub(crate) struct Start {
    pub id: u32,
    pub url: Url,
    pub module: bool,
    pub name: String,
    pub code: String,
    pub fetch: Option<Fetch>,
    pub options: Options,
}

pub(crate) fn spawn(start: Start, out: Sender<FromWorker>) -> std::io::Result<Worker> {
    let (to, messages) = channel();
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    std::thread::Builder::new().name("worker".into()).stack_size(16 * 1024 * 1024).spawn(move || {
        let id = start.id;
        // Workers have no page: an empty document stands in.
        let mut document = BaseDocument::new(DocumentConfig::default());
        let root = document.root_node().id;
        {
            let mut mutator = document.mutate();
            let name = QualName::new(None, ns!(html), "html".into());
            let html = mutator.create_element(name, Vec::new());
            mutator.append_children(root, &[html]);
        }
        let document = Rc::new(RefCell::new(document));
        let engine = match Engine::for_worker(document, &start, out.clone(), stopped.clone()) {
            Ok(engine) => engine,
            Err(error) => {
                let _ = out.send(FromWorker::Failed { id, error: error.to_string() });
                return;
            }
        };
        while !stopped.load(Ordering::Relaxed) {
            for action in engine.take_actions() {
                // A worker asks for data, it does not move the page.
                if matches!(action, Action::Fetch { .. } | Action::Socket { .. }) {
                    let _ = out.send(FromWorker::Action(action));
                }
            }
            let wait = engine.next_timer().unwrap_or(Duration::from_secs(3600));
            match messages.recv_timeout(wait) {
                Ok(ToWorker::Message(data)) => engine.deliver(data),
                Ok(ToWorker::Respond { id, status, body, headers }) => engine.respond(id, status, &body, &headers),
                Ok(ToWorker::Socket { id, event }) => engine.socket(id, event),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if engine.next_timer() == Some(Duration::ZERO) {
                engine.run_timers();
            }
        }
    })?;
    Ok(Worker { to, stop })
}
