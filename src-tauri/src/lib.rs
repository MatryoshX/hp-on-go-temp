#![forbid(unsafe_code)]

pub mod config;

/// Starts the launcher window. Kept in the library so `main.rs` stays a thin entry point.
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("failed to start the Homepage window");
}
