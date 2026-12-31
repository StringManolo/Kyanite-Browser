//! JavaScript for Kyanite: QuickJS bound to a Blitz document.

mod base64;
mod compress;
mod crypto;
mod engine;
mod modules;
mod page;
mod wasm;
mod worker;

pub use engine::{Action, Area, Cookies, DialogKind, Dialogs, Engine, Options, SocketCommand, SocketEvent, Storage};
pub use kyanite_core::csp::Csp;
pub use modules::Fetch;
pub use page::{PageDocument, Script, Source, scripts};

static LOG: std::sync::OnceLock<fn(&str)> = std::sync::OnceLock::new();

/// Where script messages and errors go, besides standard error.
pub fn set_log(sink: fn(&str)) {
    let _ = LOG.set(sink);
}

pub(crate) fn log(line: &str) {
    match LOG.get() {
        Some(sink) => sink(line),
        None => eprintln!("{line}"),
    }
}

use rquickjs::{Context, Runtime};

/// Evaluates an expression on its own. Used by the cross-build smoke test.
pub fn eval_to_string(code: &str) -> rquickjs::Result<String> {
    let runtime = Runtime::new()?;
    let context = Context::full(&runtime)?;
    context.with(|ctx| ctx.eval::<String, _>(format!("String({code})")))
}

#[cfg(test)]
mod tests;
