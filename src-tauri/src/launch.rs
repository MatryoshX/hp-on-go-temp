//! Starts apps from the config and opens URLs. Knows nothing about Tauri or the window.

use std::fmt;
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::config::{App, Config, Kind, Launch};
use crate::running::Running;

/// How long a `server` entry may take before its port must answer.
pub const SERVER_WAIT: Duration = Duration::from_secs(15);

/// A program that opens a URL, plus the fixed arguments that come before the URL.
#[derive(Clone, Copy, Debug)]
pub struct Opener<'a> {
    pub program: &'a str,
    pub leading_args: &'a [&'a str],
}

impl<'a> Opener<'a> {
    /// An opener that takes the URL as its only argument.
    pub const fn plain(program: &'a str) -> Self {
        Self {
            program,
            leading_args: &[],
        }
    }
}

/// Started directly, never through a shell. `explorer.exe` was tried first (CP3) but it
/// mistook some URLs, such as ones with `?a=1&b=2`, for a folder and opened File Explorer.
/// `url.dll,FileProtocolHandler` hands the URL to the default browser as one piece of text.
const BROWSER_OPENER: Opener<'static> = Opener {
    program: "rundll32.exe",
    leading_args: &["url.dll,FileProtocolHandler"],
};

const POLL_EVERY: Duration = Duration::from_millis(150);
const CONNECT_TIMEOUT: Duration = Duration::from_millis(200);

#[derive(Debug, PartialEq)]
pub enum LaunchError {
    UnknownId(String),
    /// Deliberately carries no URL: a query string could hold a token.
    BadUrl,
    FolderMissing(PathBuf),
    /// Something already answers on the port of a `server` that was about to be started.
    PortInUse(u16),
    /// Deliberately carries no arguments, for the same reason.
    Spawn {
        command: String,
        reason: String,
    },
    ServerExited(Option<i32>),
    ServerTimeout(Duration),
}

impl fmt::Display for LaunchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // A long id would only come from a misbehaving caller, so it is cut short.
            Self::UnknownId(id) => write!(f, "no app with id '{id:.40}'"),
            Self::BadUrl => write!(
                f,
                "the url must start with http:// or https:// and contain no spaces or quotes"
            ),
            Self::FolderMissing(path) => {
                write!(f, "the working folder does not exist: {}", path.display())
            }
            Self::PortInUse(port) => write!(
                f,
                "port {port} is already in use by another program or an earlier server; close it and try again"
            ),
            Self::Spawn { command, reason } => {
                write!(f, "'{command}' could not be started: {reason}")
            }
            Self::ServerExited(Some(code)) => {
                write!(
                    f,
                    "the server stopped before it was ready (exit code {code})"
                )
            }
            Self::ServerExited(None) => write!(f, "the server stopped before it was ready"),
            Self::ServerTimeout(limit) => write!(
                f,
                "the server did not answer within {limit:?}; it was left running"
            ),
        }
    }
}

impl std::error::Error for LaunchError {}

#[derive(Clone, Copy)]
enum Console {
    Hidden,
    Visible,
}

pub fn find<'a>(config: &'a Config, id: &str) -> Result<&'a App, LaunchError> {
    config
        .apps
        .iter()
        .find(|app| app.id == id)
        .ok_or_else(|| LaunchError::UnknownId(id.to_owned()))
}

pub fn run_by_id(config: &Config, id: &str, running: &Running) -> Result<(), LaunchError> {
    run_tracked(find(config, id)?, &BROWSER_OPENER, SERVER_WAIT, running)
}

/// Starts an app without remembering anything about it; a `server` started this way cannot
/// be stopped from the launcher. Tests and the command-line example use it.
pub fn run(app: &App) -> Result<(), LaunchError> {
    run_with(app, &BROWSER_OPENER, SERVER_WAIT)
}

/// `opener` and `wait_limit` are parameters only so tests can replace them.
pub fn run_with(app: &App, opener: &Opener, wait_limit: Duration) -> Result<(), LaunchError> {
    run_tracked(app, opener, wait_limit, &Running::default())
}

/// A `server` that is still running is not started twice: its URL is just opened again.
pub fn run_tracked(
    app: &App,
    opener: &Opener,
    wait_limit: Duration,
    running: &Running,
) -> Result<(), LaunchError> {
    match &app.kind {
        Kind::Program(launch) => start(launch, Console::Hidden).map(|_child| ()),
        Kind::Url(url) => open_url_with(opener, url),
        Kind::Server { launch, url } => {
            // Checked first so a bad url does not leave a server running.
            check_url(url)?;
            if running.is_running(&app.id) {
                return open_url_with(opener, url);
            }
            let addrs = loopback_addrs(url);
            // Otherwise the wait below would take the other program for this server.
            if let Some(taken) = addrs.iter().flatten().find(|addr| answers(addr)) {
                return Err(LaunchError::PortInUse(taken.port()));
            }
            let mut child = start(launch, Console::Visible)?;
            let waited = match addrs {
                Some(addrs) => wait_until_ready(&addrs, wait_limit, || match child.try_wait() {
                    // A clean exit may be a launcher that handed over to another process.
                    Ok(Some(status)) if !status.success() => {
                        Some(LaunchError::ServerExited(status.code()))
                    }
                    _ => None,
                }),
                None => Ok(()),
            };
            // Kept whatever the wait said, so a server that is slow or silent can be stopped.
            running.track(&app.id, child);
            waited?;
            open_url_with(opener, url)
        }
    }
}

/// A quote is refused because `rundll32` splits its own command line again, so a quote in a
/// URL could end the URL early. A real URL writes it as `%22`.
pub fn check_url(url: &str) -> Result<(), LaunchError> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"));
    match rest {
        Some(rest)
            if !rest.is_empty()
                && !url
                    .chars()
                    .any(|c| c.is_whitespace() || c.is_control() || c == '"') =>
        {
            Ok(())
        }
        _ => Err(LaunchError::BadUrl),
    }
}

fn open_url_with(opener: &Opener, url: &str) -> Result<(), LaunchError> {
    check_url(url)?;
    Command::new(opener.program)
        .args(opener.leading_args)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_child| ())
        .map_err(|error| spawn_error(opener.program, &error))
}

/// The command and its arguments stay separate all the way to the OS, so characters such
/// as `&` or `|` are plain text. A program without a console gets no standard streams.
fn start(launch: &Launch, console: Console) -> Result<Child, LaunchError> {
    if !launch.cwd.is_dir() {
        return Err(LaunchError::FolderMissing(launch.cwd.clone()));
    }
    let mut command = Command::new(&launch.command);
    command.args(&launch.args).current_dir(&launch.cwd);
    if matches!(console, Console::Hidden) {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
    }
    set_console(&mut command, console);
    command
        .spawn()
        .map_err(|error| spawn_error(&launch.command, &error))
}

#[cfg(windows)]
fn set_console(command: &mut Command, console: Console) {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(match console {
        Console::Hidden => CREATE_NO_WINDOW,
        Console::Visible => CREATE_NEW_CONSOLE,
    });
}

#[cfg(not(windows))]
fn set_console(_command: &mut Command, _console: Console) {}

fn spawn_error(command: &str, error: &std::io::Error) -> LaunchError {
    let reason = match error.kind() {
        ErrorKind::NotFound => "not found (check the name and that it is installed)".to_owned(),
        ErrorKind::PermissionDenied => "permission denied".to_owned(),
        _ => error.to_string(),
    };
    LaunchError::Spawn {
        command: command.to_owned(),
        reason,
    }
}

/// The addresses to probe, or `None` when the url is not a local one. Only `localhost` and
/// loopback addresses are ever probed, so the launcher makes no network connection and no
/// name lookup of its own.
fn loopback_addrs(url: &str) -> Option<Vec<SocketAddr>> {
    let (rest, default_port) = match url.strip_prefix("https://") {
        Some(rest) => (rest, 443),
        None => (url.strip_prefix("http://")?, 80),
    };
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.contains('@') {
        return None;
    }
    let (host, port) = split_host_port(authority, default_port)?;
    let ips: Vec<IpAddr> = if host.eq_ignore_ascii_case("localhost") {
        vec![Ipv4Addr::LOCALHOST.into(), Ipv6Addr::LOCALHOST.into()]
    } else {
        let ip: IpAddr = host.parse().ok()?;
        ip.is_loopback().then_some(vec![ip])?
    };
    Some(
        ips.into_iter()
            .map(|ip| SocketAddr::new(ip, port))
            .collect(),
    )
}

fn split_host_port(authority: &str, default_port: u16) -> Option<(&str, u16)> {
    if let Some(rest) = authority.strip_prefix('[') {
        let (host, after) = rest.split_once(']')?;
        let port = match after {
            "" => default_port,
            _ => after.strip_prefix(':')?.parse().ok()?,
        };
        return Some((host, port));
    }
    match authority.rsplit_once(':') {
        // An unbracketed IPv6 address is ambiguous, so it is not treated as host and port.
        Some((host, _)) if host.contains(':') => None,
        Some((host, port)) => Some((host, port.parse().ok()?)),
        None => Some((authority, default_port)),
    }
}

fn answers(addr: &SocketAddr) -> bool {
    TcpStream::connect_timeout(addr, CONNECT_TIMEOUT).is_ok()
}

/// Polls until one address accepts a connection. `failed` reports that the server process
/// is already gone, which ends the wait early.
fn wait_until_ready(
    addrs: &[SocketAddr],
    limit: Duration,
    mut failed: impl FnMut() -> Option<LaunchError>,
) -> Result<(), LaunchError> {
    let deadline = Instant::now() + limit;
    loop {
        if addrs.iter().any(answers) {
            return Ok(());
        }
        if let Some(error) = failed() {
            return Err(error);
        }
        if Instant::now() >= deadline {
            return Err(LaunchError::ServerTimeout(limit));
        }
        std::thread::sleep(POLL_EVERY);
    }
}

#[cfg(test)]
mod tests;
