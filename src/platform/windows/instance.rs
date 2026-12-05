use windows::{
    Win32::{Foundation::*, System::Threading::*, UI::WindowsAndMessaging::*},
    core::{PCWSTR, Result, w},
};

pub(super) struct Handle(pub HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
/// Existence of a session-local named mutex grants ownership, including while the UI starts.
pub struct Instance {
    _handle: Handle,
}
impl Instance {
    pub fn acquire() -> Result<Option<Self>> {
        let instance = Self::named("Local\\DeskPlay.Instance")?;
        if instance.is_none() || existing_window().is_some() {
            notify_existing(false);
            return Ok(None);
        }
        Ok(instance)
    }
    pub(super) fn named(name: &str) -> Result<Option<Self>> {
        let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
        // SAFETY: owns the returned handle; no mutex waits or ownership transfers are needed.
        unsafe {
            let handle = Handle(CreateMutexW(None, false, PCWSTR(wide.as_ptr()))?);
            if GetLastError() == ERROR_ALREADY_EXISTS {
                Ok(None)
            } else {
                Ok(Some(Self { _handle: handle }))
            }
        }
    }
}
fn existing_window() -> Option<HWND> {
    unsafe { FindWindowW(w!("DeskPlayWindow"), w!("DeskPlay")).ok() }
}
pub fn notify_existing(exit: bool) {
    if let Some(hwnd) = existing_window() {
        unsafe {
            if !exit {
                let mut pid = 0;
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                let _ = AllowSetForegroundWindow(pid);
            }
            // Existing native commands also work when updating from a pre-single-instance release.
            let _ = PostMessageW(
                Some(hwnd),
                WM_COMMAND,
                WPARAM(if exit { 104 } else { 100 }),
                LPARAM(0),
            );
        }
    }
}
