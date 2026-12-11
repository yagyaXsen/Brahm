fn main() {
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
        "quit",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("build feasibility metadata");
}
