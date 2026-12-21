//! Reads and validates the list of apps. Knows nothing about Tauri or the window.

use std::collections::HashSet;
use std::fmt;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// Highest config format this build understands.
pub const SUPPORTED_VERSION: i64 = 1;

#[derive(Debug)]
pub struct Config {
    pub apps: Vec<App>,
}

#[derive(Debug)]
pub struct App {
    pub id: String,
    pub name: String,
    /// Optional heading the card is listed under.
    pub category: Option<String>,
    pub kind: Kind,
}

#[derive(Debug, PartialEq)]
pub enum Kind {
    Program(Launch),
    Url(String),
    Server { launch: Launch, url: String },
}

/// A program and its arguments are kept apart so no shell is ever needed.
#[derive(Debug, PartialEq)]
pub struct Launch {
    pub command: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
}

#[derive(Debug)]
pub enum ConfigError {
    NotFound,
    Read(std::io::Error),
    Syntax { line: usize, message: String },
    MissingVersion,
    UnsupportedVersion(i64),
    Entry { id: String, message: String },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "config file not found"),
            Self::Read(error) => write!(f, "cannot read the config file: {error}"),
            Self::Syntax { line, message } => write!(f, "line {line}: {message}"),
            Self::MissingVersion => write!(f, "missing 'version = {SUPPORTED_VERSION}'"),
            Self::UnsupportedVersion(found) => write!(
                f,
                "config version {found} is not supported (this build reads {SUPPORTED_VERSION})"
            ),
            Self::Entry { id, message } => write!(f, "app '{id}': {message}"),
        }
    }
}

impl std::error::Error for ConfigError {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    // Checked before this struct is read; listed so it is not an unknown field.
    #[serde(rename = "version")]
    _version: i64,
    #[serde(default)]
    apps: Vec<RawApp>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawApp {
    id: String,
    name: String,
    category: Option<String>,
    kind: String,
    command: Option<String>,
    args: Option<Vec<String>>,
    cwd: Option<PathBuf>,
    url: Option<String>,
}

/// `config.local.toml` in the repository root. The folder is fixed when the app is built.
pub fn default_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).with_file_name("config.local.toml")
}

pub fn load(path: &Path) -> Result<Config, ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|error| match error.kind() {
        ErrorKind::NotFound => ConfigError::NotFound,
        _ => ConfigError::Read(error),
    })?;
    parse(&text)
}

pub fn parse(text: &str) -> Result<Config, ConfigError> {
    // The version is checked first: a newer format may have fields we do not know.
    let table: toml::Table = toml::from_str(text).map_err(|e| syntax_error(text, &e))?;
    match table.get("version").and_then(toml::Value::as_integer) {
        None => return Err(ConfigError::MissingVersion),
        Some(SUPPORTED_VERSION) => {}
        Some(other) => return Err(ConfigError::UnsupportedVersion(other)),
    }
    let raw: RawConfig = toml::from_str(text).map_err(|e| syntax_error(text, &e))?;

    let mut ids = HashSet::new();
    let mut apps = Vec::with_capacity(raw.apps.len());
    for entry in raw.apps {
        let app = validate(entry)?;
        if !ids.insert(app.id.clone()) {
            return Err(entry_error(&app.id, "duplicate id"));
        }
        apps.push(app);
    }
    Ok(Config { apps })
}

fn syntax_error(text: &str, error: &toml::de::Error) -> ConfigError {
    let start = error.span().map_or(0, |span| span.start);
    let before = &text.as_bytes()[..start.min(text.len())];
    let message = error.message();
    // These messages quote the offending value, which could be a secret.
    let message = if message.starts_with("invalid type") || message.starts_with("invalid value") {
        "wrong type of value"
    } else {
        message
    };
    ConfigError::Syntax {
        line: before.iter().filter(|&&byte| byte == b'\n').count() + 1,
        message: message.to_owned(),
    }
}

fn entry_error(id: &str, message: impl Into<String>) -> ConfigError {
    ConfigError::Entry {
        id: id.to_owned(),
        message: message.into(),
    }
}

fn validate(raw: RawApp) -> Result<App, ConfigError> {
    let RawApp {
        id,
        name,
        category,
        kind,
        command,
        args,
        cwd,
        url,
    } = raw;
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_".contains(c);
    if id.is_empty() || !id.chars().all(allowed) {
        return Err(entry_error(&id, "id must use only a-z, 0-9, '-' or '_'"));
    }
    if name.trim().is_empty() {
        return Err(entry_error(&id, "name is empty"));
    }
    let category = category.map(|text| text.trim().to_owned());
    if category.as_deref() == Some("") {
        return Err(entry_error(&id, "category is empty"));
    }

    let (runs, opens) = match kind.as_str() {
        "program" => (true, false),
        "url" => (false, true),
        "server" => (true, true),
        _ => return Err(entry_error(&id, format!("unknown kind '{kind}'"))),
    };
    let unused = [
        ("command", !runs && command.is_some()),
        ("args", !runs && args.is_some()),
        ("cwd", !runs && cwd.is_some()),
        ("url", !opens && url.is_some()),
    ];
    if let Some((field, _)) = unused.iter().find(|(_, present)| *present) {
        return Err(entry_error(
            &id,
            format!("kind '{kind}' does not use '{field}'"),
        ));
    }

    let missing = |field: &str| entry_error(&id, format!("kind '{kind}' needs '{field}'"));
    let launch = if runs {
        let command = command
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| missing("command"))?;
        let cwd = cwd.ok_or_else(|| missing("cwd"))?;
        if !cwd.is_absolute() {
            return Err(entry_error(&id, "cwd must be an absolute path"));
        }
        Some(Launch {
            command,
            args: args.unwrap_or_default(),
            cwd,
        })
    } else {
        None
    };
    let url = if opens {
        let url = url.ok_or_else(|| missing("url"))?;
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(entry_error(&id, "url must start with http:// or https://"));
        }
        Some(url)
    } else {
        None
    };

    let kind = match (launch, url) {
        (Some(launch), Some(url)) => Kind::Server { launch, url },
        (Some(launch), None) => Kind::Program(launch),
        (None, Some(url)) => Kind::Url(url),
        (None, None) => unreachable!("every kind runs a command or opens a url"),
    };
    Ok(App {
        id,
        name,
        category,
        kind,
    })
}

#[cfg(test)]
mod tests;
