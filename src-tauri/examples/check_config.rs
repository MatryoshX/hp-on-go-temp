//! Prints what the launcher reads from the local config file, or why it is rejected.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use homepage_lib::config;

fn main() -> ExitCode {
    let path = config::default_path();
    println!("Reading {}", path.display());
    match config::load(&path) {
        Ok(config) => {
            for app in &config.apps {
                println!("{}: {}", app.id, app.name);
            }
            println!("OK, {} app(s)", config.apps.len());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
