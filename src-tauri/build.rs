use std::env;
use std::path::Path;

use tauri_build::{Attributes, WindowsAttributes};

fn main() {
    let mut attributes = Attributes::new();
    if env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|toolchain| toolchain == "msvc") {
        embed_windows_manifest();
        attributes = attributes.windows_attributes(WindowsAttributes::new_without_app_manifest());
    }
    tauri_build::try_build(attributes).expect("the Tauri build script failed");
}

// Tauri gives its manifest to the app only. The test program needs it too: without it Windows loads
// an old Common Controls library that lacks a function Tauri imports, and the program cannot start.
fn embed_windows_manifest() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("windows/app.manifest");
    println!("cargo:rerun-if-changed={}", manifest.display());
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
}
