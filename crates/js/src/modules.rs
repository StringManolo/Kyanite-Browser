//! ES modules (`<script type="module">` and `import`), and where their
//! sources come from.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use rquickjs::loader::{ImportAttributes, Loader, Resolver};
use rquickjs::module::Declared;
use rquickjs::{CatchResultExt, Ctx, Error, Function, Module, Result};
use url::Url;

/// Gets the text of a script. Blocks until it has it.
pub type Fetch = Rc<dyn Fn(&Url) -> std::result::Result<String, String>>;

pub(crate) struct Sources {
    pub page: Url,
    /// Sources already at hand, by address.
    pub known: RefCell<HashMap<String, String>>,
    pub fetch: RefCell<Option<Fetch>>,
    /// The end of the current turn; time spent downloading does not count.
    pub deadline: Rc<Cell<Instant>>,
}

impl Sources {
    pub fn get(&self, address: &str) -> std::result::Result<String, String> {
        if let Some(code) = self.known.borrow().get(address) {
            return Ok(code.clone());
        }
        let url = Url::parse(address).map_err(|e| e.to_string())?;
        let fetch = self.fetch.borrow().clone().ok_or("nothing to download with")?;
        let started = Instant::now();
        let code = fetch(&url)?;
        self.deadline.set(self.deadline.get() + started.elapsed());
        self.known.borrow_mut().insert(address.to_owned(), code.clone());
        Ok(code)
    }
}

pub(crate) struct Modules(pub Rc<Sources>);

impl Resolver for Modules {
    fn resolve<'js>(&mut self, _: &Ctx<'js>, base: &str, name: &str, _: Option<ImportAttributes<'js>>) -> Result<String> {
        // Classic scripts have no address of their own: they use the page's.
        let base_url = Url::parse(base).unwrap_or_else(|_| self.0.page.clone());
        let relative = name.starts_with("./") || name.starts_with("../") || name.starts_with('/');
        let url = if relative { base_url.join(name).ok() } else { Url::parse(name).ok() };
        match url {
            Some(url) if matches!(url.scheme(), "http" | "https" | "data") => Ok(url.into()),
            _ => Err(Error::new_resolving(base, name)),
        }
    }
}

impl Loader for Modules {
    fn load<'js>(&mut self, ctx: &Ctx<'js>, name: &str, _: Option<ImportAttributes<'js>>) -> Result<Module<'js, Declared>> {
        let code = self.0.get(name).map_err(|e| Error::new_loading_message(name, e))?;
        declare(ctx, name, code)
    }
}

fn declare<'js>(ctx: &Ctx<'js>, name: &str, code: String) -> Result<Module<'js, Declared>> {
    let module = Module::declare(ctx.clone(), name, code)?;
    module.meta()?.set("url", name)?;
    Ok(module)
}

/// Runs a module. Errors that come later, after an `await` or in an import,
/// are reported by the page.
pub(crate) fn run<'js>(ctx: &Ctx<'js>, name: &str, code: String) -> Result<()> {
    let (_, promise) = declare(ctx, name, code).and_then(Module::eval)?;
    ctx.globals().get::<_, Function>("__watch").catch(ctx).map_err(|_| Error::Unknown)?.call((promise, name))
}
