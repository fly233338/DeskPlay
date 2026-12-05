use crate::shared::settings::Settings;
use std::{io, path::PathBuf};
fn path() -> io::Result<PathBuf> {
    crate::platform::windows::data_file("settings.ini")
}
pub fn load() -> Settings {
    path()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| Settings::parse(&s))
        .unwrap_or_default()
}
pub fn save(settings: Settings) -> io::Result<()> {
    let file = path()?;
    crate::platform::windows::write_file(&file, settings.encode().as_bytes())
}
