//! A log that survives crashes: every line is written at once to a file.
//! `KYANITE_LOG` sets the path (default `~/.kyanite-browser.log`).

use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::OnceLock;

static FILE: OnceLock<Option<File>> = OnceLock::new();

pub fn path() -> PathBuf {
    if let Some(path) = std::env::var_os("KYANITE_LOG") {
        return path.into();
    }
    crate::data::home().join(".kyanite-browser.log")
}

/// Set in the process that does the work; its parent writes the log.
const CHILD: &str = "KYANITE_CHILD";

/// Runs the program again as a child and copies everything it says to the
/// terminal and the log, then how it ended. A segmentation fault or a kill
/// cannot be reported by the process that suffers it. Returns the child's exit
/// code, or `None` in the child, which goes on to do the work.
pub fn supervise() -> Option<i32> {
    if std::env::var_os(CHILD).is_some() {
        return None;
    }
    let mut command = Command::new(std::env::current_exe().ok()?);
    command.args(std::env::args_os().skip(1)).env(CHILD, "1").stderr(Stdio::piped());
    if std::env::var_os("RUST_BACKTRACE").is_none() {
        command.env("RUST_BACKTRACE", "1");
    }
    let mut child = command.spawn().ok()?;
    let mut file = File::create(path()).ok();
    let mut keep = |text: &[u8]| {
        let _ = std::io::stderr().write_all(text);
        if let Some(file) = file.as_mut() {
            let _ = file.write_all(text);
        }
    };
    if let Some(output) = child.stderr.take() {
        let mut output = BufReader::new(output);
        let mut text = Vec::new();
        while output.read_until(b'\n', &mut text).is_ok_and(|n| n > 0) {
            keep(&text);
            text.clear();
        }
    }
    let status = child.wait().ok()?;
    if !status.success() {
        keep(format!("kyanite-browser stopped: {}\n", ending(status)).as_bytes());
    }
    Some(status.code().unwrap_or_else(|| 128 + signal_of(status).unwrap_or(0)))
}

#[cfg(unix)]
fn signal_of(status: ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(&status)
}

/// Windows reports crashes as exit codes.
#[cfg(not(unix))]
fn signal_of(_status: ExitStatus) -> Option<i32> {
    None
}

fn ending(status: ExitStatus) -> String {
    let Some(signal) = signal_of(status) else {
        return format!("exit code {}", status.code().unwrap_or(-1));
    };
    let name = match signal {
        4 => " (illegal instruction)",
        6 => " (abort)",
        7 => " (bus error)",
        9 => " (killed by the system, often for lack of memory)",
        11 => " (segmentation fault)",
        31 => " (system call not allowed)",
        _ => "",
    };
    format!("signal {signal}{name}")
}

/// In the child, records panics with their place and backtrace. Without a
/// parent (it could not be started) the lines go to the file directly.
pub fn init() {
    if std::env::var_os(CHILD).is_none() {
        let file = File::create(path())
            .and_then(|_| OpenOptions::new().append(true).open(path()))
            .ok();
        let _ = FILE.set(file);
    }
    #[cfg(all(unix, target_env = "gnu"))]
    crash::watch();
    std::panic::set_hook(Box::new(|panic| {
        // The message first: walking the stack can itself abort on some
        // systems, and would take the message with it.
        line(&format!("PANIC {panic}"));
        line(&std::backtrace::Backtrace::force_capture().to_string());
    }));
}

pub fn line(text: &str) {
    eprintln!("{text}");
    if let Some(Some(mut file)) = FILE.get().map(Option::as_ref) {
        let _ = writeln!(file, "{text}");
    }
}

/// Writes where the process was when something made it abort.
#[cfg(all(unix, target_env = "gnu"))]
#[allow(unsafe_code)]
mod crash {
    extern "C" fn report(signal: libc::c_int) {
        // Only calls that are safe inside a signal handler, and no allocation.
        unsafe {
            let head = b"crash: the process is aborting, stack follows\n";
            libc::write(2, head.as_ptr().cast(), head.len());
            let mut frames = [std::ptr::null_mut(); 64];
            let count = libc::backtrace(frames.as_mut_ptr(), frames.len() as libc::c_int);
            libc::backtrace_symbols_fd(frames.as_ptr(), count, 2);
            libc::signal(signal, libc::SIG_DFL);
            libc::raise(signal);
        }
    }

    pub fn watch() {
        let handler = report as extern "C" fn(libc::c_int) as libc::sighandler_t;
        // Segmentation faults are left to Rust, which recognises stack overflows.
        for signal in [libc::SIGABRT, libc::SIGILL, libc::SIGSYS] {
            unsafe {
                libc::signal(signal, handler);
            }
        }
    }
}
