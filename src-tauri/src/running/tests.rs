use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::*;

/// A process that does nothing for a minute, unless it is stopped first.
fn sleeper() -> Child {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("ping.exe");
        command.args(["-n", "60", "127.0.0.1"]);
        command
    } else {
        let mut command = Command::new("sleep");
        command.arg("60");
        command
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start a sleeping process")
}

/// A process that exits at once.
fn quick() -> Child {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("ping.exe");
        command.args(["-n", "1", "127.0.0.1"]);
        command
    } else {
        Command::new("true")
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start a short process")
}

#[test]
fn a_tracked_process_is_listed_until_it_is_stopped() {
    let running = Running::default();
    running.track("b", sleeper());
    running.track("a", sleeper());
    assert_eq!(running.ids(), ["a", "b"]);
    assert!(running.is_running("a"));
    assert_eq!(running.stop("a"), Ok(()));
    assert_eq!(running.ids(), ["b"]);
    assert!(!running.is_running("a"));
    assert_eq!(running.stop("b"), Ok(()));
    assert!(running.ids().is_empty());
}

#[test]
fn stopping_ends_the_process_for_real() {
    let running = Running::default();
    let child = sleeper();
    let pid = child.id();
    running.track("s", child);
    running.stop("s").expect("stopped");
    // `stop` waits for the process, so it is gone and no zombie is left behind.
    #[cfg(target_os = "linux")]
    assert!(!std::path::Path::new(&format!("/proc/{pid}")).exists());
    let _ = pid;
}

#[test]
fn an_unknown_or_already_stopped_id_is_not_running() {
    let running = Running::default();
    assert_eq!(running.stop("nope"), Err(StopError::NotRunning));
    running.track("s", sleeper());
    running.stop("s").expect("stopped");
    assert_eq!(running.stop("s"), Err(StopError::NotRunning));
}

#[test]
fn a_process_that_exited_on_its_own_is_forgotten() {
    let running = Running::default();
    running.track("q", quick());
    let deadline = Instant::now() + Duration::from_secs(20);
    while running.is_running("q") {
        assert!(Instant::now() < deadline, "the short process never ended");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(running.ids().is_empty());
    assert_eq!(running.stop("q"), Err(StopError::NotRunning));
}

#[test]
fn tracking_an_id_again_replaces_the_old_entry() {
    let running = Running::default();
    running.track("s", sleeper());
    running.track("s", sleeper());
    assert_eq!(running.ids(), ["s"]);
    running.stop("s").expect("stopped");
}

#[test]
fn errors_say_nothing_about_the_command() {
    assert_eq!(StopError::NotRunning.to_string(), "this app is not running");
    assert_eq!(
        StopError::Failed.to_string(),
        "the process could not be stopped"
    );
}
