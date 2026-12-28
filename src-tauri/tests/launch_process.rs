//! Starts real processes with the `echo_args` example as the test program.

use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use homepage_lib::config::{self, App, Kind, Launch};
use homepage_lib::launch::{run_by_id, run_tracked, run_with, LaunchError, Opener};
use homepage_lib::running::{Running, StopError};

const NO_OPENER: Opener = Opener::plain("homepage-test-opener-that-does-not-exist");

/// The `echo_args` example, built once and found by asking cargo.
fn helper() -> String {
    static PATH: OnceLock<String> = OnceLock::new();
    PATH.get_or_init(build_helper).clone()
}

/// Guessing the path from the test executable broke when cargo moved its build output
/// (CI, CP3.1). Cargo's JSON messages name the finished file, whatever the layout.
fn build_helper() -> String {
    let output = Command::new(env!("CARGO"))
        .args(["build", "--locked", "--example", "echo_args"])
        .args(["--message-format=json", "--manifest-path"])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .output()
        .expect("run cargo");
    assert!(output.status.success(), "cargo could not build echo_args");
    let text = String::from_utf8(output.stdout).expect("cargo output is UTF-8");
    text.lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|message| message["reason"] == "compiler-artifact")
        .filter(|message| message["target"]["name"] == "echo_args")
        .find_map(|message| message["executable"].as_str().map(str::to_owned))
        .expect("cargo reported no echo_args executable")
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
        category: None,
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
        &NO_OPENER,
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
        &NO_OPENER,
        Duration::from_secs(1),
    )
    .expect_err("not started");
    assert!(matches!(&error, LaunchError::Spawn { reason, .. } if reason.contains("not found")));
    assert!(!error.to_string().contains("s3cr3t"));

    let gone = dir.join("gone");
    let error = run_with(
        &app(Kind::Program(launch(&gone, &[secret]))),
        &NO_OPENER,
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
        run_by_id(&config, "nope", &Running::default()),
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
            &NO_OPENER,
            Duration::from_secs(1),
        );
        assert_eq!(result, Err(LaunchError::BadUrl), "{url}");
    }
    // A good url does get as far as starting the opener.
    let result = run_with(
        &app(Kind::Url("https://example.com/?a=1&b=2".into())),
        &NO_OPENER,
        Duration::from_secs(1),
    );
    assert!(
        matches!(result, Err(LaunchError::Spawn { command, .. }) if command == NO_OPENER.program)
    );
}

#[test]
fn a_bad_server_url_starts_nothing() {
    let (dir, report) = scratch("badurl");
    let server = Kind::Server {
        launch: launch(&dir, &[&report]),
        url: "ftp://127.0.0.1:1".into(),
    };
    assert_eq!(
        run_with(
            &app(server),
            &Opener::plain(&helper()),
            Duration::from_secs(1)
        ),
        Err(LaunchError::BadUrl)
    );
    std::thread::sleep(Duration::from_millis(500));
    assert!(!Path::new(&report).exists(), "the server was started");
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn a_server_that_answers_gets_its_url_opened() {
    let (dir, report) = scratch("ready");
    let running = Running::default();
    // The test program doubles as the opener: it starts, so the url was handed over.
    run_tracked(
        &app(listening_server(&dir, &report)),
        &Opener::plain(&helper()),
        Duration::from_secs(10),
        &running,
    )
    .expect("opened");
    read_report(&report);
    running.stop("t").expect("stopped");
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn a_server_that_dies_is_reported_with_its_exit_code() {
    let (dir, report) = scratch("dies");
    let server = Kind::Server {
        launch: launch(&dir, &[&report, "--fail"]),
        url: format!("http://127.0.0.1:{}", closed_port()),
    };
    let result = run_with(&app(server), &NO_OPENER, Duration::from_secs(20));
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
    let result = run_with(&app(server), &NO_OPENER, limit);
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
    run_with(
        &app(server),
        &Opener::plain(&helper()),
        Duration::from_secs(30),
    )
    .expect("opened");
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "it waited for a remote host"
    );
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn the_opener_gets_its_fixed_arguments_first_and_the_url_as_one_argument() {
    let (dir, report) = scratch("opener");
    let url = "https://example.com/p?a=1&b=2%203#frag";
    let opener = Opener {
        program: &helper(),
        // The test program takes its report path as the first argument.
        leading_args: &[report.as_str()],
    };
    run_with(&app(Kind::Url(url.into())), &opener, Duration::from_secs(1)).expect("opened");
    let lines = read_report(&report);
    assert_eq!(lines[1..lines.len() - 1], [format!("{url:?}")]);
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

/// A `server` entry whose program opens its own port and stays alive, like a real server.
fn listening_server(dir: &Path, report: &str) -> Kind {
    let port = closed_port();
    Kind::Server {
        launch: launch(dir, &[report, &format!("--listen={port}")]),
        url: format!("http://127.0.0.1:{port}"),
    }
}

#[test]
fn a_started_server_is_listed_and_can_be_stopped() {
    let (dir, report) = scratch("track");
    let server = listening_server(&dir, &report);
    let running = Running::default();
    let program = helper();
    let opener = Opener::plain(&program);
    run_tracked(&app(server), &opener, Duration::from_secs(10), &running).expect("started");
    read_report(&report);
    assert_eq!(running.ids(), ["t"]);
    assert_eq!(running.stop("t"), Ok(()));
    assert!(running.ids().is_empty());
    assert_eq!(running.stop("t"), Err(StopError::NotRunning));
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn a_running_server_is_not_started_twice_only_its_url_is_opened() {
    let (dir, report) = scratch("twice");
    let server = listening_server(&dir, &report);
    let app = app(server);
    let running = Running::default();
    let program = helper();
    let opener = Opener::plain(&program);
    run_tracked(&app, &opener, Duration::from_secs(10), &running).expect("started");
    read_report(&report);
    fs::remove_file(&report).expect("remove the first report");

    run_tracked(&app, &opener, Duration::from_secs(10), &running).expect("opened again");
    std::thread::sleep(Duration::from_millis(500));
    assert!(!Path::new(&report).exists(), "a second server was started");
    assert_eq!(running.ids(), ["t"]);
    running.stop("t").expect("stopped");
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn a_server_that_never_answers_can_still_be_stopped() {
    let (dir, report) = scratch("silent");
    let server = Kind::Server {
        launch: launch(&dir, &[&report, "--stay"]),
        url: format!("http://127.0.0.1:{}", closed_port()),
    };
    let running = Running::default();
    let limit = Duration::from_millis(600);
    let result = run_tracked(&app(server), &NO_OPENER, limit, &running);
    assert_eq!(result, Err(LaunchError::ServerTimeout(limit)));
    assert_eq!(running.ids(), ["t"]);
    running.stop("t").expect("stopped");
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn a_server_that_died_at_start_is_not_listed() {
    let (dir, report) = scratch("died");
    let server = Kind::Server {
        launch: launch(&dir, &[&report, "--fail"]),
        url: format!("http://127.0.0.1:{}", closed_port()),
    };
    let running = Running::default();
    let result = run_tracked(&app(server), &NO_OPENER, Duration::from_secs(20), &running);
    assert_eq!(result, Err(LaunchError::ServerExited(Some(3))));
    assert!(running.ids().is_empty());
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn programs_and_urls_are_never_tracked() {
    let (dir, report) = scratch("untracked");
    let running = Running::default();
    run_tracked(
        &app(Kind::Program(launch(&dir, &[&report]))),
        &NO_OPENER,
        Duration::from_secs(1),
        &running,
    )
    .expect("started");
    read_report(&report);
    assert!(running.ids().is_empty());
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}

#[test]
fn a_port_taken_by_another_program_stops_the_server_from_starting() {
    let (dir, report) = scratch("taken");
    let other = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = other.local_addr().expect("address").port();
    let server = Kind::Server {
        launch: launch(&dir, &[&report]),
        url: format!("http://127.0.0.1:{port}"),
    };
    let running = Running::default();
    // NO_OPENER would report `Spawn` if the other program's page were about to be opened.
    let error = run_tracked(&app(server), &NO_OPENER, Duration::from_secs(5), &running)
        .expect_err("refused");
    assert!(
        error
            .to_string()
            .contains(&format!("port {port} is already in use")),
        "{error}"
    );
    assert!(running.ids().is_empty());
    std::thread::sleep(Duration::from_millis(500));
    assert!(!Path::new(&report).exists(), "the server was started");
    let _ = fs::remove_dir_all(dir.parent().expect("base"));
}
