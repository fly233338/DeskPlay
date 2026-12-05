use super::locale;
use crate::shared::language::Text;
use windows::{
    Win32::{
        Foundation::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::Result,
};
pub const MESSAGE: u32 = WM_APP + 10;
pub struct Tray {
    data: NOTIFYICONDATAW,
    notified: bool,
}
impl Tray {
    pub fn new(hwnd: HWND) -> Result<Self> {
        // SAFETY: APP_ICON belongs to this module. Without LR_SHARED the tray owns
        // the returned icon and releases it in Drop.
        let icon = unsafe {
            HICON(
                LoadImageW(
                    Some(GetModuleHandleW(None)?.into()),
                    super::APP_ICON,
                    IMAGE_ICON,
                    GetSystemMetrics(SM_CXSMICON),
                    GetSystemMetrics(SM_CYSMICON),
                    IMAGE_FLAGS(0),
                )?
                .0,
            )
        };
        let mut data = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: MESSAGE,
            hIcon: icon,
            ..Default::default()
        };
        copy("DeskPlay", &mut data.szTip);
        let tray = Self {
            data,
            notified: false,
        };
        tray.add()?;
        Ok(tray)
    }
    pub fn add(&self) -> Result<()> {
        unsafe {
            Shell_NotifyIconW(NIM_ADD, &self.data).ok()?;
            let mut data = self.data;
            data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            Shell_NotifyIconW(NIM_SETVERSION, &data).ok()
        }
    }
    pub fn notify_closed(&mut self) {
        if self.notified {
            return;
        }
        self.notified = true;
        let mut data = self.data;
        data.uFlags = NIF_INFO;
        copy("DeskPlay", &mut data.szInfoTitle);
        copy(locale::current().text(Text::TrayNotice), &mut data.szInfo);
        data.dwInfoFlags = NIIF_INFO | NIIF_RESPECT_QUIET_TIME;
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }
    pub fn menu(&self, active: bool) -> u16 {
        unsafe {
            let Ok(menu) = CreatePopupMenu() else {
                return 0;
            };
            let language = locale::current();
            for (id, key, shortcut) in [
                (100, Text::Open, ""),
                (101, if active { Text::Hide } else { Text::Play }, ""),
                (102, Text::Restart, "\tCtrl+Alt+R"),
                (103, Text::Settings, ""),
            ] {
                let title: Vec<_> = format!("{}{}", language.text(key), shortcut)
                    .encode_utf16()
                    .chain(Some(0))
                    .collect();
                let flags = if id == 102 && !active {
                    MF_STRING | MF_GRAYED
                } else {
                    MF_STRING
                };
                let _ = AppendMenuW(menu, flags, id, windows::core::PCWSTR(title.as_ptr()));
            }
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
            let exit: Vec<_> = format!("{}\tCtrl+Alt+Q", language.text(Text::Exit))
                .encode_utf16()
                .chain(Some(0))
                .collect();
            let _ = AppendMenuW(menu, MF_STRING, 104, windows::core::PCWSTR(exit.as_ptr()));
            let mut point = POINT::default();
            let _ = GetCursorPos(&mut point);
            let _ = SetForegroundWindow(self.data.hWnd);
            let command = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                point.x,
                point.y,
                None,
                self.data.hWnd,
                None,
            )
            .0;
            let _ = PostMessageW(Some(self.data.hWnd), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(menu);
            command as u16
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.data);
            let _ = DestroyIcon(self.data.hIcon);
        }
    }
}
fn copy(text: &str, destination: &mut [u16]) {
    for (slot, value) in destination.iter_mut().zip(text.encode_utf16()) {
        *slot = value;
    }
}
