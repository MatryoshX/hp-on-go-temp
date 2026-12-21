//! Launches one entry of the local config by id, the way the window will from CP4.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use homepage_lib::running::Running;
use homepage_lib::{config, launch};

fn main() -> ExitCode {
    let Some(id) = std::env::args().nth(1) else {
        eprintln!(
            "Usage: cargo run --manifest-path src-tauri/Cargo.toml --example launch_app -- <id>"
        );
        return ExitCode::from(2);
    };
    let config = match config::load(&config::default_path()) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::FAILURE;
        }
    };
    match launch::run_by_id(&config, &id, &Running::default()) {
        Ok(()) => {
            println!("Started '{id}'");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
