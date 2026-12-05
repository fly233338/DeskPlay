use crate::shared::settings::Settings;
use std::{io, path::PathBuf};
fn path() -> io::Result<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|root| PathBuf::from(root).join("DeskPlay").join("settings.ini"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Settings folder unavailable"))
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
    std::fs::create_dir_all(file.parent().unwrap())?;
    std::fs::write(file, settings.encode())
}
