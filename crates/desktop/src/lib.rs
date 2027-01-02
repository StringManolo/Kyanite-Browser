//! The Android build: the same shell as on the desktop, loaded by `MainActivity`.
#![cfg(target_os = "android")]

mod android;
mod app;
mod chrome;
#[cfg(all(unix, not(target_os = "android")))]
mod clipboard;
mod dialog;
mod i18n;
mod media;
mod pages;
mod scroll;

/// Android takes the icon from the package.
fn window_icon() -> Option<winit_core::icon::Icon> {
    None
}

#[unsafe(no_mangle)]
fn android_main(activity: android_activity::AndroidApp) {
    if let Some(files) = activity.internal_data_path() {
        // SAFETY: nothing else is running that reads the environment.
        unsafe { std::env::set_var("HOME", files) };
    }
    blitz_shell::set_android_app(activity);
    kyanite_core::log::init();
    kyanite_core::log::line(&format!("kyanite-browser {} android", env!("CARGO_PKG_VERSION")));
    kyanite_js::set_log(kyanite_core::log::line);
    if let Err(error) = app::run(std::env::var("KYANITE_START").unwrap_or_default(), false) {
        kyanite_core::log::line(&format!("could not start: {error}"));
    }
}
