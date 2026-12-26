//! `KYANITE_REPLAY=<folder made by KYANITE_DUMP>` answers every request from
//! that folder instead of the network, to debug a site offline. A request with
//! no copy fails, and the log says which.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use url::Url;

use crate::log;

struct Replay {
    folder: PathBuf,
    /// Full address, and the same without its query, to the file that has it.
    files: HashMap<String, String>,
}

fn replay() -> Option<&'static Replay> {
    static REPLAY: OnceLock<Option<Replay>> = OnceLock::new();
    REPLAY
        .get_or_init(|| {
            let folder = PathBuf::from(std::env::var_os("KYANITE_REPLAY").filter(|v| !v.is_empty())?);
            let index = std::fs::read_to_string(folder.join("index.txt")).unwrap_or_default();
            let mut files = HashMap::new();
            for (file, address) in index.lines().filter_map(|line| line.split_once('\t')) {
                // The document after its scripts ran is not what the server sent.
                if file.split('-').nth(1) == Some("dom") {
                    continue;
                }
                files.entry(address.to_owned()).or_insert_with(|| file.to_owned());
                files.entry(bare(address)).or_insert_with(|| file.to_owned());
            }
            log::line(&format!("replaying {} addresses from {}", files.len(), folder.display()));
            Some(Replay { folder, files })
        })
        .as_ref()
}

fn bare(address: &str) -> String {
    address.split(['?', '#']).next().unwrap_or(address).to_owned()
}

pub fn active() -> bool {
    replay().is_some()
}

/// The type and body kept for `url`, or why there are none.
pub fn answer(url: &Url) -> Result<(&'static str, Vec<u8>), String> {
    let replay = replay().ok_or("not replaying")?;
    let file = replay.files.get(url.as_str()).or_else(|| replay.files.get(&bare(url.as_str())));
    let Some(file) = file else {
        log::line(&format!("replay: no copy of {url}"));
        return Err("not in the replay folder".to_owned());
    };
    let body = std::fs::read(replay.folder.join(file)).map_err(|e| e.to_string())?;
    let path = url.path();
    let mime = if file.contains("-page-") {
        "text/html"
    } else if path.ends_with(".css") || path.contains("/ss/") || path.ends_with("/css2") {
        "text/css"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else if file.contains("-script-") || file.contains("-import-") {
        "text/javascript"
    } else if body.first().is_some_and(|b| matches!(b, b'{' | b'[')) {
        "application/json"
    } else {
        "text/plain"
    };
    Ok((mime, body))
}
