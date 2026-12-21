//! What the window may know about an app. Knows nothing about Tauri.

use serde::Serialize;

use crate::config::{Config, Kind};

/// The only fields of an app that leave Rust (a category is just a heading). The command, arguments, folder and URL stay
/// behind (a URL can carry a token), so the window can only ask to start an app by id.
#[derive(Debug, PartialEq, Serialize)]
pub struct AppSummary {
    pub id: String,
    pub name: String,
    pub category: Option<String>,
    pub kind: &'static str,
}

pub fn summaries(config: &Config) -> Vec<AppSummary> {
    config
        .apps
        .iter()
        .map(|app| AppSummary {
            id: app.id.clone(),
            name: app.name.clone(),
            category: app.category.clone(),
            kind: match app.kind {
                Kind::Program(_) => "program",
                Kind::Url(_) => "url",
                Kind::Server { .. } => "server",
            },
        })
        .collect()
}

#[cfg(test)]
mod tests;
