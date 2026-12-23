//! QuickJS engine. Not yet connected to the document.

use rquickjs::{Context, Runtime};

pub fn eval_to_string(code: &str) -> rquickjs::Result<String> {
    let runtime = Runtime::new()?;
    let context = Context::full(&runtime)?;
    context.with(|ctx| ctx.eval::<String, _>(format!("String({code})")))
}

#[cfg(test)]
mod tests {
    #[test]
    fn runs_javascript() {
        assert_eq!(super::eval_to_string("[1,2,3].map(x => x * 2)").unwrap(), "2,4,6");
    }
}
