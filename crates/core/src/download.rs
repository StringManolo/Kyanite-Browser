//! Names and places for downloaded files. Server names are never trusted.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use percent_encoding::percent_decode_str;
use url::Url;

pub fn directory() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_DOWNLOAD_DIR") {
        return dir.into();
    }
    PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| ".".into())).join("Downloads")
}

/// The file name from `Content-Disposition`, else from the URL.
pub fn file_name(disposition: Option<&str>, url: &Url) -> String {
    let from_header = disposition.and_then(|value| {
        value.split(';').map(str::trim).find_map(|part| {
            if let Some(v) = part.strip_prefix("filename*=") {
                let encoded = v.rsplit('\'').next()?;
                Some(percent_decode_str(encoded).decode_utf8_lossy().into_owned())
            } else {
                part.strip_prefix("filename=").map(|v| v.trim_matches('"').to_owned())
            }
        })
    });
    let name = from_header.unwrap_or_else(|| {
        let last = url.path_segments().and_then(|mut s| s.next_back()).unwrap_or("");
        percent_decode_str(last).decode_utf8_lossy().into_owned()
    });
    sanitize(&name)
}

/// No directories, control characters or hidden files.
fn sanitize(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("");
    let clean: String = base.chars().filter(|c| !c.is_control()).take(120).collect();
    let clean = clean.trim().trim_start_matches('.');
    if clean.is_empty() { "download".into() } else { clean.into() }
}

/// Creates a new file in `dir`, adding a number instead of overwriting.
pub fn create_unique(dir: &Path, name: &str) -> io::Result<(PathBuf, File)> {
    std::fs::create_dir_all(dir)?;
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s, format!(".{e}")),
        _ => (name, String::new()),
    };
    for n in 0..1000 {
        let candidate = if n == 0 { name.to_owned() } else { format!("{stem} ({n}){ext}") };
        let path = dir.join(candidate);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_cannot_leave_the_folder() {
        let url = Url::parse("http://a.test/dir/fichero%20uno.zip").unwrap();
        assert_eq!(file_name(None, &url), "fichero uno.zip");
        assert_eq!(file_name(Some("attachment; filename=\"../../.bashrc\""), &url), "bashrc");
        assert_eq!(file_name(Some("attachment; filename*=UTF-8''..%2F..%2Fx%C3%B1"), &url), "xñ");
    }

    #[test]
    fn existing_files_are_kept() {
        let dir = std::env::temp_dir().join(format!("kyanite-test-{}", std::process::id()));
        let a = create_unique(&dir, "a.txt").unwrap().0;
        let b = create_unique(&dir, "a.txt").unwrap().0;
        assert_ne!(a, b);
        assert!(b.ends_with("a (1).txt"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
