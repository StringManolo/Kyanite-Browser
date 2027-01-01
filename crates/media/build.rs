//! Links the static FFmpeg of `packaging/build-ffmpeg.sh`, building it first
//! unless `FFMPEG_PREFIX` names one already built.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=FFMPEG_PREFIX");
    println!("cargo:rerun-if-changed=src/decode.c");
    println!("cargo:rerun-if-changed=../../packaging/build-ffmpeg.sh");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let prefix = env::var_os("FFMPEG_PREFIX").map(PathBuf::from).unwrap_or_else(|| {
        let prefix = out.join("ffmpeg");
        if !prefix.join("lib/libavcodec.a").exists() {
            let mut script = Command::new("../../packaging/build-ffmpeg.sh");
            script.arg(&prefix);
            let (host, target) = (env::var("HOST").unwrap(), env::var("TARGET").unwrap());
            if host != target && target.contains("android") {
                let ndk = env::var("ANDROID_NDK_HOME").expect("set ANDROID_NDK_HOME");
                let arch = target.split('-').next().unwrap();
                let cross = format!("{ndk}/toolchains/llvm/prebuilt/linux-x86_64/bin/{arch}-linux-android");
                script.args([cross.as_str(), arch]);
            } else if host != target {
                let (cross, arch) = match target.split('-').next().unwrap() {
                    "aarch64" => ("aarch64-linux-gnu-", "aarch64"),
                    "armv7" => ("arm-linux-gnueabihf-", "arm"),
                    "x86_64" if target.contains("windows") => ("x86_64-w64-mingw32-", "x86_64"),
                    arch => panic!("no FFmpeg cross build for {arch}; set FFMPEG_PREFIX"),
                };
                script.args([cross, arch]);
            }
            assert!(script.status().expect("run build-ffmpeg.sh").success(), "FFmpeg did not build");
        }
        prefix
    });
    cc::Build::new().file("src/decode.c").include(prefix.join("include")).compile("kyanite_decode");
    println!("cargo:rustc-link-search=native={}", prefix.join("lib").display());
    for lib in ["avformat", "avcodec", "swscale", "swresample", "avutil"] {
        println!("cargo:rustc-link-lib=static={lib}");
    }
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        println!("cargo:rustc-link-lib=bcrypt");
    } else {
        println!("cargo:rustc-link-lib=m");
        println!("cargo:rustc-link-lib=dl");
    }
}
