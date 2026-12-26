//! `KYANITE_DUMP=1` keeps a copy of everything a page is made of, exactly as
//! the browser received it. `curl` may get something else: another user agent,
//! no cookies, none of the requests that scripts make.
//!
//! The copies may hold private data, so nothing is kept unless asked for.

use std::fs::{DirBuilder, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::log;

/// One folder per run, or `None` when not asked to dump.
fn folder() -> Option<&'static PathBuf> {
    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOLDER
        .get_or_init(|| {
            let asked = std::env::var_os("KYANITE_DUMP").filter(|v| !v.is_empty() && v != "0")?;
            let base = if asked == "1" {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| ".".into())).join(".kyanite-browser-dump")
            } else {
                asked.into()
            };
            let now = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs());
            let folder = base.join(format!("{now}-{}", std::process::id()));
            if let Err(error) = DirBuilder::new().recursive(true).mode(0o700).create(&folder) {
                log::line(&format!("cannot dump to {}: {error}", folder.display()));
                return None;
            }
            log::line(&format!("dumping pages to {}", folder.display()));
            Some(folder)
        })
        .as_ref()
}

/// A file name that says where the text came from.
fn name(number: usize, address: &str, kind: &str) -> String {
    let address = address.split(['?', '#']).next().unwrap_or(address);
    let address = address.split_once("://").map_or(address, |(_, rest)| rest);
    let safe: String = address
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || "-_.".contains(c) { c } else { '_' })
        .take(80)
        .collect();
    let extension = match kind {
        "page" | "dom" => ".html",
        "script" => ".js",
        _ => "",
    };
    // Addresses often end in their own extension: do not write it twice.
    let safe = safe.strip_suffix(extension).unwrap_or(&safe);
    format!("{number:04}-{kind}-{safe}{extension}")
}

/// Keeps `data`, if asked to. Images and other binary data are left out.
/// `index.txt` in the same folder has the full addresses.
pub fn save(kind: &str, address: &str, data: &[u8]) {
    let Some(folder) = folder() else { return };
    if std::str::from_utf8(data).is_err() {
        return;
    }
    static COUNT: AtomicUsize = AtomicUsize::new(1);
    let file = name(COUNT.fetch_add(1, Ordering::Relaxed), address, kind);
    let mut options = OpenOptions::new();
    options.write(true).create(true).mode(0o600);
    let written = options
        .clone()
        .truncate(true)
        .open(folder.join(&file))
        .and_then(|mut f| f.write_all(data))
        .and_then(|()| options.append(true).open(folder.join("index.txt")))
        .and_then(|mut f| writeln!(f, "{file}\t{address}"));
    if let Err(error) = written {
        log::line(&format!("cannot dump {address}: {error}"));
    }
}

#[cfg(test)]
mod tests {
    use super::name;

    #[test]
    fn names_stay_inside_the_folder() {
        assert_eq!(name(7, "https://a.test/../x/y.js?q=/z", "script"), "0007-script-a.test_.._x_y.js");
        assert!(!name(1, "https://a.test/a/b", "page").contains('/'));
    }
}
