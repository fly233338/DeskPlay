use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use windows::{Win32::Storage::FileSystem::*, core::PCWSTR};

pub fn data_file(name: &str) -> io::Result<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|p| PathBuf::from(p).join("DeskPlay").join(name))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA unavailable"))
}
/// A same-directory replacement; errors leave the previous file and live settings intact.
pub fn write_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_with(path, |file| {
        file.write_all(bytes)?;
        file.sync_all()
    })
}
fn write_with(path: &Path, write: impl FnOnce(&mut fs::File) -> io::Result<()>) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("Missing parent directory"))?;
    fs::create_dir_all(parent)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temp = parent.join(format!(
        ".{}.{}.{stamp}.tmp",
        path.file_name().unwrap().to_string_lossy(),
        std::process::id()
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let result = write(&mut file);
    drop(file);
    let result = result.and_then(|()| {
        let dest: Vec<_> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let source: Vec<_> = temp.as_os_str().encode_wide().chain(Some(0)).collect();
        // SAFETY: both null-terminated paths live through the synchronous same-volume operation.
        unsafe {
            if path.try_exists()? {
                ReplaceFileW(
                    PCWSTR(dest.as_ptr()),
                    PCWSTR(source.as_ptr()),
                    None,
                    REPLACE_FILE_FLAGS(0),
                    None,
                    None,
                )
            } else {
                MoveFileExW(
                    PCWSTR(source.as_ptr()),
                    PCWSTR(dest.as_ptr()),
                    MOVEFILE_WRITE_THROUGH,
                )
            }
        }
        .map_err(io::Error::other)
    });
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;
    #[test]
    fn replacement_keeps_old_file_on_write_or_replace_failure() {
        let dir = std::env::temp_dir().join(format!("deskplay-save-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.ini");
        write_file(&path, b"old").unwrap();
        assert!(
            write_with(&path, |f| {
                f.write_all(b"partial")?;
                Err(io::Error::other("write interrupted"))
            })
            .is_err()
        );
        assert_eq!(fs::read(&path).unwrap(), b"old");
        let locked = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&path)
            .unwrap();
        assert!(write_file(&path, b"new").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        drop(locked);
        write_file(&path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
