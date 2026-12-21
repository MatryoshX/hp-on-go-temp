//! Servers started by the launcher, remembered so they can be listed and stopped. Knows
//! nothing about Tauri or the window.

use std::collections::HashMap;
use std::fmt;
use std::process::Child;
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Debug, PartialEq)]
pub enum StopError {
    /// Never started from here, already stopped, or it exited on its own.
    NotRunning,
    /// Deliberately carries no detail; the process is still tracked and can be tried again.
    Failed,
}

impl fmt::Display for StopError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRunning => write!(f, "this app is not running"),
            Self::Failed => write!(f, "the process could not be stopped"),
        }
    }
}

impl std::error::Error for StopError {}

/// Child processes by app id. Dropping a `Child` does not stop it, so servers keep running
/// if the launcher closes; they are just no longer listed here.
#[derive(Default)]
pub struct Running {
    children: Mutex<HashMap<String, Child>>,
}

impl Running {
    pub fn track(&self, id: &str, child: Child) {
        self.lock().insert(id.to_owned(), child);
    }

    /// Ids still running, sorted. Children that have exited are forgotten on the way.
    pub fn ids(&self) -> Vec<String> {
        let mut children = self.lock();
        children.retain(|_, child| matches!(child.try_wait(), Ok(None)));
        let mut ids: Vec<String> = children.keys().cloned().collect();
        ids.sort();
        ids
    }

    pub fn is_running(&self, id: &str) -> bool {
        self.ids().iter().any(|running| running == id)
    }

    /// Ends the process and everything it started, then waits until it is gone.
    pub fn stop(&self, id: &str) -> Result<(), StopError> {
        let mut child = self.lock().remove(id).ok_or(StopError::NotRunning)?;
        if !matches!(child.try_wait(), Ok(None)) {
            return Err(StopError::NotRunning);
        }
        if kill_tree(&mut child).is_err() {
            // It may have exited by itself between the check and the kill.
            if matches!(child.try_wait(), Ok(None)) {
                self.lock().insert(id.to_owned(), child);
                return Err(StopError::Failed);
            }
            return Ok(());
        }
        let _ = child.wait();
        Ok(())
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Child>> {
        // A panic elsewhere must not make the list unusable.
        self.children.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `taskkill /T` also ends what the server started (`npm.cmd` starts `node`, for example),
/// which `Child::kill` alone would leave running. Started directly, never through a shell.
#[cfg(windows)]
fn kill_tree(child: &mut Child) -> Result<(), StopError> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let status = Command::new("taskkill.exe")
        .args(["/PID", &child.id().to_string(), "/T", "/F"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|_| StopError::Failed)?;
    if status.success() {
        Ok(())
    } else {
        Err(StopError::Failed)
    }
}

/// Only the process itself: the launcher targets Windows, and this keeps the tests honest
/// on other systems.
#[cfg(not(windows))]
fn kill_tree(child: &mut Child) -> Result<(), StopError> {
    child.kill().map_err(|_| StopError::Failed)
}

#[cfg(test)]
mod tests;
