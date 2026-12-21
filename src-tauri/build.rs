fn main() {
    // Only the commands listed here can be allowed in a capability (security rule 4).
    let manifest = tauri_build::AppManifest::new().commands(&[
        "launch_app",
        "list_apps",
        "stop_app",
        "running_apps",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to run tauri-build");
}
