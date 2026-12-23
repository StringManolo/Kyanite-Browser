//! JavaScript for Kyanite: QuickJS bound to a Blitz document.

mod engine;
mod page;

pub use engine::{Action, Engine};
pub use page::{PageDocument, Script, scripts};

use rquickjs::{Context, Runtime};

/// Evaluates an expression on its own. Used by the cross-build smoke test.
pub fn eval_to_string(code: &str) -> rquickjs::Result<String> {
    let runtime = Runtime::new()?;
    let context = Context::full(&runtime)?;
    context.with(|ctx| ctx.eval::<String, _>(format!("String({code})")))
}

#[cfg(test)]
mod tests;
