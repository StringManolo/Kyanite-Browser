//! Prototype: opens one URL in an X11 window.

use std::sync::Arc;

use anyrender_vello_cpu::VelloCpuWindowRenderer;
use blitz_net::Provider;
use blitz_shell::{BlitzApplication, BlitzShellProxy, WindowConfig, create_default_event_loop};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = std::env::args().nth(1).unwrap_or_else(|| "example.com".into());
    let url = kyanite_core::parse_address(&address)?;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let _guard = runtime.enter();

    let event_loop = create_default_event_loop();
    let (proxy, receiver) = BlitzShellProxy::new(event_loop.create_proxy());
    let net = Arc::new(Provider::new(Some(Arc::new(proxy.clone()))));
    let document = runtime.block_on(kyanite_core::load(net, url))?;

    let mut app = BlitzApplication::new(proxy, receiver);
    app.add_window(WindowConfig::new(
        Box::new(document) as _,
        VelloCpuWindowRenderer::new(),
    ));
    event_loop.run_app(Box::new(app))?;
    Ok(())
}
