#![forbid(unsafe_code)]

pub mod config;
pub mod launch;
pub mod view;

use std::sync::Arc;

use config::Config;

/// The app list read at startup, or the reason it could not be read.
struct Apps(Result<Arc<Config>, String>);

/// The only thing the window may ask for: start the entry with this id.
// Async so a `server` entry waiting for its port does not freeze the window; the
// blocking work runs on a separate thread.
#[tauri::command]
async fn launch_app(id: String, apps: tauri::State<'_, Apps>) -> Result<(), String> {
    let config = apps.0.clone()?;
    tauri::async_runtime::spawn_blocking(move || launch::run_by_id(&config, &id))
        .await
        .map_err(|_| "the launch stopped unexpectedly".to_owned())?
        .map_err(|error| error.to_string())
}

/// The list of cards to draw (id, name, kind only), or why the app list could not be read.
#[tauri::command]
fn list_apps(apps: tauri::State<'_, Apps>) -> Result<Vec<view::AppSummary>, String> {
    apps.0
        .as_ref()
        .map(|config| view::summaries(config))
        .map_err(String::clone)
}

/// Starts the launcher window. Kept in the library so `main.rs` stays a thin entry point.
pub fn run() {
    let apps = Apps(
        config::load(&config::default_path())
            .map(Arc::new)
            .map_err(|error| error.to_string()),
    );
    tauri::Builder::default()
        .manage(apps)
        .invoke_handler(tauri::generate_handler![launch_app, list_apps])
        .run(tauri::generate_context!())
        .expect("failed to start the Homepage window");
}
