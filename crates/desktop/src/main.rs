//! Kyanite Browser Desktop: an X11 window with tabs and an address bar.

mod app;
mod chrome;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    kyanite_core::log::init();
    kyanite_core::log::line(&format!(
        "kyanite-browser {} {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH
    ));
    let address = std::env::args().nth(1).unwrap_or_else(|| "example.com".into());
    app::run(kyanite_core::parse_address(&address)?)
}
