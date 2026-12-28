use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    build_media_helper();
    tauri_build::build()
}

/// Compiles `crates/media-helper` (see its docs) with plain `rustc` for every
/// Mac architecture whose standard library is installed, joins them with
/// `lipo` and leaves `$OUT_DIR/media-helper.dylib` for `media.rs` to embed.
/// Both architectures are built even for a single-architecture app, because
/// the helper runs inside `/usr/bin/perl`, not inside the app.
fn build_media_helper() {
    let src = PathBuf::from("../crates/media-helper/src/lib.rs");
    println!("cargo:rerun-if-changed={}", src.display());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dest = out.join("media-helper.dylib");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        fs::write(&dest, []).unwrap();
        return;
    }
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
    let release = env::var("PROFILE").as_deref() == Ok("release");

    let mut built = Vec::new();
    for (arch, triple) in [("aarch64", "aarch64-apple-darwin"), ("x86_64", "x86_64-apple-darwin")] {
        let file = out.join(format!("media-helper-{arch}.dylib"));
        let ok = Command::new(&rustc)
            .args(["--edition=2021", "--crate-type=cdylib", "--crate-name=super_notch_media", "-Copt-level=3"])
            .args(["--target", triple, "-o"])
            .arg(&file)
            .arg(&src)
            .status()
            .is_ok_and(|s| s.success());
        if ok {
            built.push(file);
        } else if arch == target_arch {
            panic!("could not build the media helper for {triple}");
        } else if release {
            println!(
                "cargo:warning=media helper: no {triple} standard library, so Now Playing will not work on {arch} Macs (rustup target add {triple})"
            );
        }
    }
    if built.len() == 1 {
        fs::copy(&built[0], &dest).unwrap();
    } else {
        let ok = Command::new("lipo").arg("-create").args(&built).arg("-output").arg(&dest).status();
        assert!(ok.is_ok_and(|s| s.success()), "lipo failed for the media helper");
    }
}
