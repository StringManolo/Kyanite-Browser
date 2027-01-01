fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // The static FFmpeg has assembly that reaches its own tables directly,
    // which a shared library only allows with its symbols bound to itself.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-cdylib-link-arg=-Wl,-Bsymbolic");
    }
}
