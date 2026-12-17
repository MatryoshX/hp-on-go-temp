#![forbid(unsafe_code)]
// Release builds must not open a console window next to the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    homepage_lib::run();
}
