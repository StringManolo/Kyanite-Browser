//! WebAssembly on the wasmi interpreter.
//!
//! An import does not call into JavaScript from inside the interpreter: it
//! suspends the call, the JavaScript side runs the function and resumes. So the
//! store is free while scripts run, and they may call back in or grow memory.
//! Values cross as strings.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;
use std::time::{Duration, Instant};

use rquickjs::{ArrayBuffer, Ctx, Exception, Function, TypedArray, qjs};
use wasmi::{
    Config, Engine, Extern, ExternType, Func, Instance, Memory, Module, Nullable, Ref, ResumableCall,
    ResumableCallHostTrap, Store, StoreLimits, StoreLimitsBuilder, Table, Val, ValType,
};

/// Longest one call may run. Key derivation is slow when interpreted.
const CALL_TIME: Duration = Duration::from_secs(60);
const FUEL: u64 = 50_000_000;
const MEMORY_LIMIT: usize = 512 * 1024 * 1024;

#[derive(Debug)]
struct Suspend {
    import: usize,
    args: Vec<Val>,
}

impl fmt::Display for Suspend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "call of import {}", self.import)
    }
}

impl wasmi::errors::HostError for Suspend {}

struct Waiting {
    trap: ResumableCallHostTrap,
    outputs: Vec<Val>,
    results: Vec<ValType>,
}

struct Running {
    store: Store<StoreLimits>,
    instance: Instance,
    /// Result types of the imported functions, by import position.
    imports: HashMap<usize, Vec<ValType>>,
    /// Memories and tables that were imported, by the name JavaScript uses.
    given: HashMap<String, Extern>,
    /// Calls suspended at an import, innermost last.
    waiting: Vec<Waiting>,
}

struct State {
    engine: Engine,
    modules: Vec<Module>,
    instances: Vec<Running>,
}

type Result<T> = std::result::Result<T, String>;

fn text(value: &Val) -> String {
    match value {
        Val::I32(x) => format!("i{x}"),
        Val::I64(x) => format!("l{x}"),
        Val::F32(x) => format!("f{}", f32::from_bits(x.to_bits())),
        Val::F64(x) => format!("f{}", f64::from_bits(x.to_bits())),
        _ => "n".to_owned(),
    }
}

fn integer(text: &str) -> i64 {
    // Wraps like `ToInt32` and `BigInt.asIntN` do.
    text.parse::<i128>().map(|x| x as i64).unwrap_or_else(|_| {
        let x = text.parse::<f64>().unwrap_or(0.0);
        if x.is_finite() { x as i128 as i64 } else { 0 }
    })
}

fn value(ty: ValType, text: &str) -> Val {
    let number = || text.parse::<f64>().unwrap_or(f64::NAN);
    match ty {
        ValType::I32 => Val::I32(integer(text) as i32),
        ValType::I64 => Val::I64(integer(text)),
        ValType::F32 => Val::F32((number() as f32).into()),
        ValType::F64 => Val::F64(number().into()),
        other => Val::default_for_ty(other),
    }
}

fn kind(ty: &ExternType) -> &'static str {
    match ty {
        ExternType::Func(_) => "function",
        ExternType::Global(_) => "global",
        ExternType::Memory(_) => "memory",
        ExternType::Table(_) => "table",
    }
}

impl State {
    fn module(&self, id: usize) -> Result<Module> {
        self.modules.get(id).cloned().ok_or_else(|| "no such module".to_owned())
    }

    fn running(&mut self, id: usize) -> Result<&mut Running> {
        self.instances.get_mut(id).ok_or_else(|| "no such instance".to_owned())
    }

    fn compile(&mut self, bytes: &[u8]) -> Result<usize> {
        self.modules.push(Module::new(&self.engine, bytes).map_err(|e| e.to_string())?);
        Ok(self.modules.len() - 1)
    }

    /// `values` holds, by import position, the value of each imported global.
    fn instantiate(&mut self, id: usize, values: &[String]) -> Result<usize> {
        let module = self.module(id)?;
        let limits = StoreLimitsBuilder::new().memory_size(MEMORY_LIMIT).build();
        let mut store = Store::new(&self.engine, limits);
        store.limiter(|limits| limits);
        let (mut externs, mut imports, mut given) = (Vec::new(), HashMap::new(), HashMap::new());
        for (i, import) in module.imports().enumerate() {
            let item: Extern = match import.ty() {
                ExternType::Func(ty) => {
                    imports.insert(i, ty.results().to_vec());
                    Func::new(&mut store, ty.clone(), move |_, inputs, _| {
                        Err(wasmi::Error::host(Suspend { import: i, args: inputs.to_vec() }))
                    })
                    .into()
                }
                ExternType::Global(ty) => {
                    let start = value(ty.content(), values.get(i).map_or("0", String::as_str));
                    wasmi::Global::new(&mut store, start, ty.mutability()).into()
                }
                ExternType::Memory(ty) => {
                    let memory = Memory::new(&mut store, *ty).map_err(|e| e.to_string())?;
                    given.insert(format!("#{i}"), memory.into());
                    memory.into()
                }
                ExternType::Table(ty) => {
                    let null = Ref::from(Nullable::<Func>::Null);
                    let table = Table::new(&mut store, *ty, null).map_err(|e| e.to_string())?;
                    given.insert(format!("#{i}"), table.into());
                    table.into()
                }
            };
            externs.push(item);
        }
        store.set_fuel(FUEL * 20).map_err(|e| e.to_string())?;
        let instance = Instance::new(&mut store, &module, &externs).map_err(|e| e.to_string())?;
        self.instances.push(Running { store, instance, imports, given, waiting: Vec::new() });
        Ok(self.instances.len() - 1)
    }
}

impl Running {
    fn export(&self, name: &str) -> Option<Extern> {
        self.given.get(name).copied().or_else(|| self.instance.get_export(&self.store, name))
    }

    fn memory(&self, name: &str) -> Result<Memory> {
        self.export(name).and_then(Extern::into_memory).ok_or_else(|| format!("no memory {name}"))
    }

    /// Exported functions by name, and `table:index` for those in a table.
    fn function(&mut self, name: &str) -> Result<Func> {
        if let Some((table, index)) = name.rsplit_once('\u{1}') {
            let table = self.export(table).and_then(Extern::into_table).ok_or("no such table")?;
            let found = table.get(&self.store, index.parse().map_err(|_| "bad index")?);
            return match found {
                Some(Ref::Func(Nullable::Val(f))) => Ok(f),
                _ => Err("no function at that place of the table".to_owned()),
            };
        }
        self.export(name).and_then(Extern::into_func).ok_or_else(|| format!("no function {name}"))
    }

    fn call(&mut self, name: &str, args: &[String], deadline: Instant) -> Result<Vec<String>> {
        let func = self.function(name)?;
        let ty = func.ty(&self.store);
        let inputs: Vec<Val> =
            ty.params().iter().enumerate().map(|(i, &t)| value(t, args.get(i).map_or("", String::as_str))).collect();
        let mut outputs: Vec<Val> = ty.results().iter().map(|&t| Val::default_for_ty(t)).collect();
        self.store.set_fuel(FUEL).map_err(|e| e.to_string())?;
        let call = func.call_resumable(&mut self.store, &inputs, &mut outputs);
        self.follow(call, outputs, deadline)
    }

    fn resume(&mut self, results: &[String], deadline: Instant) -> Result<Vec<String>> {
        let Waiting { trap, mut outputs, results: types } = self.waiting.pop().ok_or("nothing to resume")?;
        let inputs: Vec<Val> =
            types.iter().enumerate().map(|(i, &t)| value(t, results.get(i).map_or("", String::as_str))).collect();
        self.store.set_fuel(FUEL).map_err(|e| e.to_string())?;
        let call = trap.resume(&mut self.store, &inputs, &mut outputs);
        self.follow(call, outputs, deadline)
    }

    /// Runs until the call ends or wants an import.
    fn follow(
        &mut self,
        mut call: std::result::Result<ResumableCall, wasmi::Error>,
        mut outputs: Vec<Val>,
        deadline: Instant,
    ) -> Result<Vec<String>> {
        loop {
            match call.map_err(|e| e.to_string())? {
                ResumableCall::Finished => {
                    return Ok(std::iter::once("ok".to_owned()).chain(outputs.iter().map(text)).collect());
                }
                ResumableCall::HostTrap(trap) => {
                    let suspend = trap.host_error().downcast_ref::<Suspend>().ok_or_else(|| trap.host_error().to_string())?;
                    let results = self.imports.get(&suspend.import).cloned().unwrap_or_default();
                    let out = ["call".to_owned(), suspend.import.to_string()]
                        .into_iter()
                        .chain(suspend.args.iter().map(text))
                        .collect();
                    self.waiting.push(Waiting { trap, outputs, results });
                    return Ok(out);
                }
                ResumableCall::OutOfFuel(paused) => {
                    if Instant::now() > deadline {
                        return Err("the call ran for too long".to_owned());
                    }
                    let fuel = paused.required_fuel().max(FUEL);
                    self.store.set_fuel(fuel).map_err(|e| e.to_string())?;
                    call = paused.resume(&mut self.store, &mut outputs);
                }
            }
        }
    }
}

/// A view of wasm memory, not a copy. JavaScript detaches it as soon as the
/// memory grows, before any script runs again.
#[allow(unsafe_code)]
fn view<'js>(ctx: Ctx<'js>, data: *mut u8, length: usize) -> rquickjs::Result<ArrayBuffer<'js>> {
    // SAFETY: `data` is valid for `length` bytes while the instance lives and
    // its memory does not grow; without a free function QuickJS never frees it,
    // and the returned value owns the one reference it creates.
    let value = unsafe {
        let raw = qjs::JS_NewArrayBuffer(ctx.as_raw().as_ptr(), data, length as _, 0, None, std::ptr::null_mut(), false);
        rquickjs::Value::from_raw(ctx.clone(), raw)
    };
    ArrayBuffer::from_value(value).ok_or_else(|| Exception::throw_message(&ctx, "wasm: no buffer"))
}

fn check<T>(ctx: &Ctx<'_>, result: Result<T>) -> rquickjs::Result<T> {
    result.map_err(|e| Exception::throw_message(ctx, &format!("wasm: {e}")))
}

/// Defines the `__wasm…` functions of one context.
#[allow(unsafe_code)]
pub(crate) fn install<'js>(ctx: &Ctx<'js>, turn: Rc<Cell<Instant>>) -> rquickjs::Result<()> {
    let mut config = Config::default();
    config.consume_fuel(true);
    let state = Rc::new(RefCell::new(State {
        engine: Engine::new(&config),
        modules: Vec::new(),
        instances: Vec::new(),
    }));
    let globals = ctx.globals();
    macro_rules! native {
        ($name:literal, $f:expr) => {
            globals.set($name, Function::new(ctx.clone(), $f)?)?
        };
    }
    let s = state.clone();
    native!("__wasmCompile", move |ctx: Ctx<'_>, bytes: TypedArray<'_, u8>| -> rquickjs::Result<usize> {
        // SAFETY: copied at once, with no script running in between.
        let bytes = unsafe { bytes.as_bytes() }.unwrap_or_default().to_vec();
        check(&ctx, s.borrow_mut().compile(&bytes))
    });
    let s = state.clone();
    native!("__wasmShape", move |ctx: Ctx<'_>, id: usize, exports: bool| -> rquickjs::Result<Vec<Vec<String>>> {
        let module = check(&ctx, s.borrow().module(id))?;
        Ok(if exports {
            module.exports().map(|e| vec![e.name().to_owned(), kind(e.ty()).to_owned()]).collect()
        } else {
            module
                .imports()
                .map(|i| vec![i.module().to_owned(), i.name().to_owned(), kind(i.ty()).to_owned()])
                .collect()
        })
    });
    let s = state.clone();
    native!("__wasmInstantiate", move |ctx: Ctx<'_>, id: usize, values: Vec<String>| -> rquickjs::Result<usize> {
        check(&ctx, s.borrow_mut().instantiate(id, &values))
    });
    let (s, limit) = (state.clone(), turn.clone());
    native!("__wasmCall", move |ctx: Ctx<'_>, id: usize, name: String, args: Vec<String>| {
        let started = Instant::now();
        let out = s.borrow_mut().running(id).and_then(|r| r.call(&name, &args, started + CALL_TIME));
        // The turn of the script is not used up by the wait.
        limit.set(limit.get() + started.elapsed());
        check(&ctx, out)
    });
    let (s, limit) = (state.clone(), turn);
    native!("__wasmResume", move |ctx: Ctx<'_>, id: usize, results: Vec<String>| {
        let started = Instant::now();
        let out = s.borrow_mut().running(id).and_then(|r| r.resume(&results, started + CALL_TIME));
        limit.set(limit.get() + started.elapsed());
        check(&ctx, out)
    });
    let s = state.clone();
    // An import threw: the suspended call is given up.
    native!("__wasmAbandon", move |id: usize| {
        if let Ok(running) = s.borrow_mut().running(id) {
            running.waiting.pop();
        }
    });
    let s = state.clone();
    // Where a memory is now, to know when a view of it went stale.
    native!("__wasmSpan", move |ctx: Ctx<'_>, id: usize, name: String| -> rquickjs::Result<String> {
        let mut state = s.borrow_mut();
        let span = state.running(id).and_then(|r| {
            let memory = r.memory(&name)?;
            Ok(format!("{:p}:{}", memory.data_ptr(&r.store), memory.data_size(&r.store)))
        });
        check(&ctx, span)
    });
    let s = state.clone();
    native!("__wasmView", move |ctx: Ctx<'js>, id: usize, name: String| -> rquickjs::Result<ArrayBuffer<'js>> {
        let found = s.borrow_mut().running(id).and_then(|r| {
            let memory = r.memory(&name)?;
            Ok((memory.data_ptr(&r.store), memory.data_size(&r.store)))
        });
        let (data, length) = check(&ctx, found)?;
        view(ctx, data, length)
    });
    native!("__wasmDetach", |mut buffer: ArrayBuffer<'js>| buffer.detach());
    let s = state.clone();
    native!("__wasmGrow", move |ctx: Ctx<'_>, id: usize, name: String, pages: u32| -> rquickjs::Result<u32> {
        let mut state = s.borrow_mut();
        let grown = state.running(id).and_then(|r| {
            let memory = r.memory(&name)?;
            memory.grow(&mut r.store, pages.into()).map_err(|e| e.to_string())
        });
        check(&ctx, grown).map(|x| x as u32)
    });
    let s = state.clone();
    native!("__wasmGlobal", move |ctx: Ctx<'_>, id: usize, name: String| -> rquickjs::Result<String> {
        let mut state = s.borrow_mut();
        let found = state.running(id).and_then(|r| {
            let global = r.export(&name).and_then(Extern::into_global).ok_or("no such global")?;
            Ok(text(&global.get(&r.store)))
        });
        check(&ctx, found)
    });
    Ok(())
}
