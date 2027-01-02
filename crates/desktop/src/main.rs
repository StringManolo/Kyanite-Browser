//! Kyanite Browser Desktop: an X11 window with tabs and an address bar.

// Android starts in lib.rs instead.
#![cfg_attr(target_os = "android", allow(dead_code))]

#[cfg(target_os = "android")]
mod android;
mod media;
mod app;
mod chrome;
#[cfg(all(unix, not(target_os = "android")))]
mod clipboard;
mod dialog;
mod i18n;
mod pages;
mod scroll;

/// The icon of the window, stored as raw 128x128 RGBA.
fn window_icon() -> Option<winit_core::icon::Icon> {
    let rgba = include_bytes!("../assets/icon-128.rgba").to_vec();
    winit_core::icon::RgbaIcon::new(rgba, 128, 128).ok().map(Into::into)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Some(code) = kyanite_core::log::supervise() {
        std::process::exit(code);
    }
    kyanite_core::log::init();
    kyanite_core::log::line(&format!(
        "kyanite-browser {} {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH
    ));
    kyanite_core::log::line(&format!(
        "DISPLAY={} /dev/shm={}",
        std::env::var("DISPLAY").unwrap_or_default(),
        std::path::Path::new("/dev/shm").is_dir()
    ));
    // Script messages and errors also go to the log file.
    kyanite_js::set_log(kyanite_core::log::line);
    let mut start = String::new();
    let mut app_mode = false;
    // Chromium's spelling, so that a launcher needs no changes; other flags of it are ignored.
    for argument in std::env::args().skip(1) {
        if let Some(url) = argument.strip_prefix("--app=") {
            (start, app_mode) = (url.to_owned(), true);
        } else if let Some(proxy) = argument.strip_prefix("--proxy-server=") {
            kyanite_core::config::force_proxy(proxy.to_owned());
        } else if !argument.starts_with("--") {
            start = argument;
        }
    }
    app::run(start, app_mode)
}
