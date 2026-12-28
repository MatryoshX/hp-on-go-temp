//! Test helper for `tests/launch_process.rs`. Writes its working folder and its arguments
//! (one per line, in debug form) to the file named by the first argument, then a `done`
//! line. With `--fail` among the arguments it exits with code 3; with `--stay` it keeps
//! running for a minute, like a server (tests stop it).
//! `--listen=PORT` also opens that loopback port first, then stays the same way.

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(report) = args.next() else {
        return ExitCode::from(2);
    };
    let rest: Vec<String> = args.collect();
    let cwd = std::env::current_dir().map(|path| path.display().to_string());
    let mut lines = vec![cwd.unwrap_or_default()];
    lines.extend(rest.iter().map(|arg| format!("{arg:?}")));
    lines.push("done".to_owned());
    // Ignored on purpose: the opener test passes a URL here, which is not a usable path.
    let _ = std::fs::write(report, lines.join("\n"));
    let port = rest.iter().find_map(|arg| arg.strip_prefix("--listen="));
    // Held until the process ends; a port that cannot be opened is a failed server.
    let listener = match port.map(|port| std::net::TcpListener::bind(format!("127.0.0.1:{port}"))) {
        Some(Err(_)) => return ExitCode::from(4),
        listener => listener,
    };
    if listener.is_some() || rest.iter().any(|arg| arg == "--stay") {
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
    if rest.iter().any(|arg| arg == "--fail") {
        ExitCode::from(3)
    } else {
        ExitCode::SUCCESS
    }
}
