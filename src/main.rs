#![windows_subsystem = "windows"]

mod app;
mod games;
mod platform;
mod shared;

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--exit") {
        platform::windows::notify_existing(true);
        return;
    }
    if let Err(error) = app::run() {
        platform::windows::show_error(&format!("DeskPlay could not start: {error}"));
    }
}
