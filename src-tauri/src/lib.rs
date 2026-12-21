#![forbid(unsafe_code)]

pub mod config;
pub mod launch;
pub mod running;
pub mod view;

use std::sync::Arc;

use config::Config;
use running::Running;

/// The app list read at startup, or the reason it could not be read.
struct Apps(Result<Arc<Config>, String>);

/// Start the entry with this id. A `server` that is already running is only opened again.
// Async so a `server` entry waiting for its port does not freeze the window; the
// blocking work runs on a separate thread.
#[tauri::command]
async fn launch_app(
    id: String,
    apps: tauri::State<'_, Apps>,
    running: tauri::State<'_, Arc<Running>>,
) -> Result<(), String> {
    let config = apps.0.clone()?;
    let running = Arc::clone(&running);
    tauri::async_runtime::spawn_blocking(move || launch::run_by_id(&config, &id, &running))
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

/// Ends a `server` this launcher started, by id, together with the processes it started.
#[tauri::command]
fn stop_app(id: String, running: tauri::State<'_, Arc<Running>>) -> Result<(), String> {
    running.stop(&id).map_err(|error| error.to_string())
}

/// Ids of the servers that are running right now.
#[tauri::command]
fn running_apps(running: tauri::State<'_, Arc<Running>>) -> Vec<String> {
    running.ids()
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
        .manage(Arc::new(Running::default()))
        .invoke_handler(tauri::generate_handler![
            launch_app,
            list_apps,
            stop_app,
            running_apps
        ])
        .run(tauri::generate_context!())
        .expect("failed to start the Homepage window");
}
