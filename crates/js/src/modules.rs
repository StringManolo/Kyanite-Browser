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

use crate::Csp;

/// Gets the text of a script. Blocks until it has it.
pub type Fetch = std::sync::Arc<dyn Fn(&Url) -> std::result::Result<String, String> + Send + Sync>;

/// `<script type="importmap">`: what bare names like `react` stand for.
#[derive(Default)]
pub(crate) struct ImportMap {
    imports: Vec<(String, String)>,
    scopes: Vec<(String, Vec<(String, String)>)>,
}

fn is_relative(name: &str) -> bool {
    name.starts_with("./") || name.starts_with("../") || name.starts_with('/')
}

/// The address a specifier writes down, or `None` for a bare name.
fn address(name: &str, base: &Url) -> Option<Url> {
    if is_relative(name) { base.join(name).ok() } else { Url::parse(name).ok() }
}

impl ImportMap {
    pub fn add(&mut self, json: &str, page: &Url) -> std::result::Result<(), String> {
        let value: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let table = |value: Option<&serde_json::Value>| -> Vec<(String, String)> {
            let mut list: Vec<(String, String)> = value
                .and_then(|v| v.as_object())
                .into_iter()
                .flatten()
                .filter_map(|(key, value)| {
                    let key = address(key, page).map_or_else(|| key.clone(), String::from);
                    Some((key, address(value.as_str()?, page)?.into()))
                })
                .collect();
            // The longest prefix wins.
            list.sort_by_key(|(key, _)| std::cmp::Reverse(key.len()));
            list
        };
        self.imports.extend(table(value.get("imports")));
        for (prefix, entries) in value.get("scopes").and_then(|v| v.as_object()).into_iter().flatten() {
            if let Ok(prefix) = page.join(prefix) {
                self.scopes.push((prefix.into(), table(Some(entries))));
            }
        }
        self.imports.sort_by_key(|(key, _)| std::cmp::Reverse(key.len()));
        self.scopes.sort_by_key(|(prefix, _)| std::cmp::Reverse(prefix.len()));
        Ok(())
    }

    fn look(table: &[(String, String)], name: &str) -> Option<String> {
        table.iter().find_map(|(key, value)| {
            if key == name {
                Some(value.clone())
            } else {
                let rest = name.strip_prefix(key.as_str()).filter(|_| key.ends_with('/'))?;
                Some(format!("{value}{rest}"))
            }
        })
    }

    /// What `name`, imported by the module at `base`, is mapped to.
    fn find(&self, name: &str, base: &str) -> Option<String> {
        self.scopes
            .iter()
            .filter(|(prefix, _)| base == prefix || prefix.ends_with('/') && base.starts_with(prefix.as_str()))
            .find_map(|(_, table)| Self::look(table, name))
            .or_else(|| Self::look(&self.imports, name))
    }
}

pub(crate) struct Sources {
    pub page: Url,
    pub map: RefCell<ImportMap>,
    /// Sources already at hand, by address.
    pub known: RefCell<HashMap<String, String>>,
    pub fetch: RefCell<Option<Fetch>>,
    /// What the page lets itself import.
    pub csp: RefCell<std::sync::Arc<Csp>>,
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
        let written = address(name, &base_url);
        let key = written.as_ref().map_or(name, Url::as_str);
        let url = match self.0.map.borrow().find(key, base_url.as_str()) {
            Some(mapped) => Url::parse(&mapped).ok(),
            None => written,
        };
        match url {
            Some(url) if matches!(url.scheme(), "http" | "https" | "data") => Ok(url.into()),
            _ => Err(Error::new_resolving(base, name)),
        }
    }
}

impl Loader for Modules {
    fn load<'js>(&mut self, ctx: &Ctx<'js>, name: &str, _: Option<ImportAttributes<'js>>) -> Result<Module<'js, Declared>> {
        let known = self.0.known.borrow().contains_key(name);
        if !known && !Url::parse(name).is_ok_and(|url| self.0.csp.borrow().allows_import(&url)) {
            return Err(Error::new_loading_message(name, "blocked by the page's Content-Security-Policy"));
        }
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
