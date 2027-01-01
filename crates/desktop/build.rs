fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // The static FFmpeg has assembly that reaches its own tables directly,
    // which a shared library only allows with its symbols bound to itself.
    let os = std::env::var("CARGO_CFG_TARGET_OS");
    // Windows gives the main thread 1 MiB; scripts alone may use two.
    if os.as_deref() == Ok("windows") {
        println!("cargo:rustc-link-arg-bins=-Wl,--stack,16777216");
    }
    if os.as_deref() == Ok("android") {
        println!("cargo:rustc-cdylib-link-arg=-Wl,-Bsymbolic");
    }
}
