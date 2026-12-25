//! What sites keep in `localStorage` and `indexedDB`, one file per origin.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::rc::Rc;

use serde::{Deserialize, Serialize};

use crate::data::{directory, read, write};

pub type Area = Rc<RefCell<BTreeMap<String, String>>>;

#[derive(Default, Serialize, Deserialize)]
struct File {
    origin: String,
    local: BTreeMap<String, String>,
    databases: BTreeMap<String, String>,
}

struct Kept {
    local: Area,
    databases: Area,
    saved: File,
}

/// The storage of every site visited since the browser started.
#[derive(Default)]
pub struct Sites {
    /// `None` keeps everything in memory, for private tabs.
    dir: Option<PathBuf>,
    open: HashMap<String, Kept>,
}

fn file_name(origin: &str) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, origin.as_bytes());
    let hex: String = digest.as_ref().iter().take(16).map(|b| format!("{b:02x}")).collect();
    format!("{hex}.json")
}

impl Sites {
    pub fn load() -> Self {
        Self { dir: Some(directory().join("storage")), open: HashMap::new() }
    }

    pub fn in_memory() -> Self {
        Self::default()
    }

    /// The `localStorage` and the databases of an origin.
    pub fn areas(&mut self, origin: &str) -> (Area, Area) {
        let kept = self.open.entry(origin.to_owned()).or_insert_with(|| {
            let saved: File = self.dir.as_ref().map(|d| read(&d.join(file_name(origin)))).unwrap_or_default();
            Kept {
                local: Rc::new(RefCell::new(saved.local.clone())),
                databases: Rc::new(RefCell::new(saved.databases.clone())),
                saved,
            }
        });
        (kept.local.clone(), kept.databases.clone())
    }

    /// Writes what scripts changed.
    pub fn flush(&mut self) {
        let Some(dir) = &self.dir else { return };
        for (origin, kept) in &mut self.open {
            let (Ok(local), Ok(databases)) = (kept.local.try_borrow(), kept.databases.try_borrow()) else { continue };
            if *local == kept.saved.local && *databases == kept.saved.databases {
                continue;
            }
            kept.saved = File { origin: origin.clone(), local: local.clone(), databases: databases.clone() };
            write(&dir.join(file_name(origin)), &kept.saved);
        }
    }

    pub fn clear(&mut self) {
        for kept in self.open.values_mut() {
            kept.local.borrow_mut().clear();
            kept.databases.borrow_mut().clear();
            kept.saved = File::default();
        }
        if let Some(dir) = &self.dir {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
