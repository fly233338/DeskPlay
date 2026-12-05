#![windows_subsystem = "windows"]

mod app;
mod games;
mod platform;
mod shared;

fn main() {
    if let Err(error) = app::run() {
        platform::windows::show_error(&format!("DeskPlay could not start: {error}"));
    }
}
