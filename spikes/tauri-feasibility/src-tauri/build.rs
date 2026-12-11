#[cfg(target_os = "macos")]
fn build_recognition() {
    use std::{env, path::PathBuf, process::Command};
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    let object = out.join("recognition.o");
    let archive = out.join("libbrahm_recognition.a");
    let target = env::var("CARGO_CFG_TARGET_ARCH").expect("target architecture");
    let arch = if target == "aarch64" {
        "arm64"
    } else {
        &target
    };
    let status = Command::new("xcrun")
        .args([
            "clang",
            "-arch",
            arch,
            "-mmacosx-version-min=14.0",
            "-fobjc-arc",
            "-c",
            "native/recognition.m",
            "-o",
        ])
        .arg(&object)
        .status()
        .expect("run Apple clang");
    assert!(status.success(), "build macOS speech recognition");
    let status = Command::new("xcrun")
        .args(["ar", "rcs"])
        .arg(&archive)
        .arg(&object)
        .status()
        .expect("run Apple ar");
    assert!(status.success(), "archive macOS speech recognition");
    println!("cargo:rerun-if-changed=native/recognition.m");
    println!("cargo:rerun-if-changed=Info.plist");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=brahm_recognition");
    for framework in ["Foundation", "AVFoundation", "Speech"] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        build_recognition();
    }
    let manifest = tauri_build::AppManifest::new().commands(&[
        "snapshot",
        "create_sample",
        "act",
        "reconcile",
        "open_overlay",
        "dismiss",
        "set_paused",
        "speech_sample",
        "stop_speech",
        "voice_configure",
        "voice_start",
        "voice_submit",
        "voice_cancel",
        "voice_action",
        "quit",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("build feasibility metadata");
}
