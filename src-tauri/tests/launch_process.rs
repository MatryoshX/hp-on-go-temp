//! Starts real processes with the `echo_args` example as the test program.

use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use homepage_lib::config::{self, App, Kind, Launch};
use homepage_lib::launch::{run_by_id, run_with, LaunchError};

const NO_OPENER: &str = "homepage-test-opener-that-does-not-exist";

/// Cargo builds examples before running tests, next to the test executables.
fn helper() -> String {
    let exe = std::env::current_exe().expect("test executable");
    let debug_dir = exe.parent().and_then(Path::parent).expect("target dir");
    let name = format!("echo_args{}", std::env::consts::EXE_SUFFIX);
    let path = debug_dir.join("examples").join(name);
    assert!(path.is_file(), "missing {}", path.display());
    path.display().to_string()
}

/// A fresh folder whose name has a space, plus a report path outside it.
fn scratch(name: &str) -> (PathBuf, String) {
    let base = std::env::temp_dir().join(format!("homepage-cp3-{}-{name}", std::process::id()));
    let dir = base.join("my tools");
    fs::create_dir_all(&dir).expect("create folder");
    let report = base.join("report.txt").display().to_string();
    (dir, report)
}

fn app(kind: Kind) -> App {
    App {
        id: "t".into(),
        name: "T".into(),
        kind,
    }
}

fn launch(cwd: &Path, args: &[&str]) -> Launch {
    Launch {
        command: helper(),
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        cwd: cwd.to_path_buf(),
    }
}

fn read_report(path: &str) -> Vec<String> {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Ok(text) = fs::read_to_string(path) {
            if text.ends_with("done") {
                return text.lines().map(str::to_owned).collect();
            }
        }
        assert!(
            Instant::now() < deadline,
            "the test program wrote no report"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn closed_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    listener.local_addr().expect("address").port()
}

#[test]
fn arguments_arrive_unchanged_in_the_given_folder() {
    let (dir, report) = scratch("args");
    let tricky = [
        "a b",
        "x&y",
        "p|q",
        "100%PATH%",
        "^caret",
        "say \"hi\"",
        "<>",
        "",
        "trailing\\",
        "日本語 Générateur",
    ];
    let mut args = vec![report.as_str()];
    args.extend(tricky);
    run_with(
        &app(Kind::Program(launch(&dir, &args))),
        NO_OPENER,
        Duration::from_secs(1),
    )
    .expect("started");

    let lines = read_report(&report);
    let reported = fs::canonicalize(&lines[0]).expect("reported folder");
    assert_eq!(reported, fs::canonicalize(&dir).expect("folder"));
    let expected: Vec<String> = tricky.iter().map(|arg| format!("{arg:?}")).collect();
    assert_eq!(lines[1..lines.len() - 1], expected[..]);
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn a_missing_program_or_folder_is_reported_without_the_arguments() {
    let (dir, _) = scratch("missing");
    let secret = "--token=s3cr3t";
    let mut missing_program = launch(&dir, &[secret]);
    missing_program.command = "homepage-no-such-program".into();
    let error = run_with(
        &app(Kind::Program(missing_program)),
        NO_OPENER,
        Duration::from_secs(1),
    )
    .expect_err("not started");
    assert!(matches!(&error, LaunchError::Spawn { reason, .. } if reason.contains("not found")));
    assert!(!error.to_string().contains("s3cr3t"));

    let gone = dir.join("gone");
    let error = run_with(
        &app(Kind::Program(launch(&gone, &[secret]))),
        NO_OPENER,
        Duration::from_secs(1),
    )
    .expect_err("not started");
    assert_eq!(error, LaunchError::FolderMissing(gone));
    assert!(!error.to_string().contains("s3cr3t"));
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn unknown_ids_are_rejected() {
    let config = config::parse("version = 1\n").expect("valid");
    assert_eq!(
        run_by_id(&config, "nope"),
        Err(LaunchError::UnknownId("nope".into()))
    );
}

#[test]
fn urls_other_than_http_and_https_never_reach_the_opener() {
    for url in [
        "javascript:alert(1)",
        "file:///c:/windows/notepad.exe",
        "ftp://x",
        "http://a b",
    ] {
        let result = run_with(
            &app(Kind::Url(url.into())),
            NO_OPENER,
            Duration::from_secs(1),
        );
        assert_eq!(result, Err(LaunchError::BadUrl), "{url}");
    }
    // A good url does get as far as starting the opener.
    let result = run_with(
        &app(Kind::Url("https://example.com/?a=1&b=2".into())),
        NO_OPENER,
        Duration::from_secs(1),
    );
    assert!(matches!(result, Err(LaunchError::Spawn { command, .. }) if command == NO_OPENER));
}

#[test]
fn a_bad_server_url_starts_nothing() {
    let (dir, report) = scratch("badurl");
    let server = Kind::Server {
        launch: launch(&dir, &[&report]),
        url: "ftp://127.0.0.1:1".into(),
    };
    assert_eq!(
        run_with(&app(server), &helper(), Duration::from_secs(1)),
        Err(LaunchError::BadUrl)
    );
    std::thread::sleep(Duration::from_millis(500));
    assert!(!Path::new(&report).exists(), "the server was started");
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn a_server_that_answers_gets_its_url_opened() {
    let (dir, report) = scratch("ready");
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!(
        "http://127.0.0.1:{}",
        listener.local_addr().expect("address").port()
    );
    let server = Kind::Server {
        launch: launch(&dir, &[&report]),
        url,
    };
    // The test program doubles as the opener: it starts, so the url was handed over.
    run_with(&app(server), &helper(), Duration::from_secs(10)).expect("opened");
    read_report(&report);
    drop(listener);
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn a_server_that_dies_is_reported_with_its_exit_code() {
    let (dir, report) = scratch("dies");
    let server = Kind::Server {
        launch: launch(&dir, &[&report, "--fail"]),
        url: format!("http://127.0.0.1:{}", closed_port()),
    };
    let result = run_with(&app(server), NO_OPENER, Duration::from_secs(20));
    assert_eq!(result, Err(LaunchError::ServerExited(Some(3))));
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn a_server_that_never_answers_times_out_and_the_url_stays_closed() {
    let (dir, report) = scratch("timeout");
    // Exits with code 0 at once, like a launcher that handed over to another process.
    let server = Kind::Server {
        launch: launch(&dir, &[&report]),
        url: format!("http://127.0.0.1:{}", closed_port()),
    };
    let limit = Duration::from_millis(600);
    let result = run_with(&app(server), NO_OPENER, limit);
    assert_eq!(result, Err(LaunchError::ServerTimeout(limit)));
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn a_remote_server_url_is_opened_without_waiting() {
    let (dir, report) = scratch("remote");
    let server = Kind::Server {
        launch: launch(&dir, &[&report]),
        url: "http://example.invalid:8000".into(),
    };
    let started = Instant::now();
    run_with(&app(server), &helper(), Duration::from_secs(30)).expect("opened");
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "it waited for a remote host"
    );
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}
