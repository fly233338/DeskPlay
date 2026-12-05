use super::{CAPTURING, SETTINGS, Window, create_window, make_button, panel, set_text};
use crate::shared::settings::{Settings, SettingsPage};
use windows::{
    Win32::{
        Foundation::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::SetFocus, WindowsAndMessaging::*},
    },
    core::{Result, w},
};

pub struct SettingsWindow {
    pub window: Window,
    pub draft: Settings,
    pub page: SettingsPage,
    shortcut: HWND,
    source: HWND,
    trajectory: HWND,
    status: HWND,
    _font: panel::Font,
}
impl SettingsWindow {
    pub fn new(control: HWND, settings: Settings, page: SettingsPage) -> Result<Self> {
        unsafe {
            panel::set_settings_page(page);
            let scale = GetDpiForWindow(control) as f32 / 96.0;
            let mut bounds = RECT::default();
            GetWindowRect(control, &mut bounds)?;
            if IsIconic(control).as_bool() {
                bounds.left = 120;
                bounds.top = 120;
            }
            bounds.right = bounds.left + (320.0 * scale) as i32;
            bounds.bottom = bounds.top + (340.0 * scale) as i32;
            let window = create_window(
                w!("DeskPlay Settings"),
                WS_POPUP | WS_SYSMENU | WS_CLIPCHILDREN,
                WS_EX_TOOLWINDOW,
                bounds,
            )?;
            SETTINGS.with(|slot| slot.set(window.0));
            panel::round_size(window.0, scale, 320.0, 340.0)?;
            let shortcut = make_button(
                window.0,
                13,
                w!("Shortcut"),
                panel::rect(scale, 20., 94., 280., 34.),
            )?;
            let source = make_button(
                window.0,
                14,
                w!("Desktop icons"),
                panel::rect(scale, 20., 164., 280., 34.),
            )?;
            let trajectory = make_button(
                window.0,
                15,
                w!("On"),
                panel::rect(scale, 230., 210., 70., 32.),
            )?;
            for (id, label, x, y, width, height) in [
                (11, w!("Save"), 20., 284., 180., 36.),
                (12, w!("Defaults"), 212., 284., 88., 36.),
                (16, w!("Close"), 274., 20., 26., 26.),
            ] {
                make_button(window.0, id, label, panel::rect(scale, x, y, width, height))?;
            }
            let status = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!(""),
                WS_CHILD | WS_VISIBLE,
                (20.0 * scale) as i32,
                (248.0 * scale) as i32,
                (280.0 * scale) as i32,
                (22.0 * scale) as i32,
                Some(window.0),
                None,
                Some(GetModuleHandleW(None)?.into()),
                None,
            )?;
            let font = panel::Font::status(scale)?;
            SendMessageW(
                status,
                WM_SETFONT,
                Some(WPARAM(font.0.0 as usize)),
                Some(LPARAM(1)),
            );
            let form = Self {
                window,
                draft: settings,
                page,
                shortcut,
                source,
                trajectory,
                status,
                _font: font,
            };
            form.update();
            let _ = ShowWindow(form.window.0, SW_SHOW);
            let _ = SetForegroundWindow(form.window.0);
            Ok(form)
        }
    }
    pub fn update(&self) {
        set_text(self.shortcut, &self.draft.shortcut.label());
        for (index, hwnd) in [self.source, self.trajectory].into_iter().enumerate() {
            if let Some(option) = self.page.options.get(index) {
                set_text(hwnd, option.value(self.draft));
            }
            unsafe {
                let _ = ShowWindow(
                    hwnd,
                    if index < self.page.options.len() {
                        SW_SHOWNA
                    } else {
                        SW_HIDE
                    },
                );
            }
        }
    }
    pub fn toggle(&mut self, index: usize) {
        if let Some(option) = self.page.options.get(index) {
            option.toggle(&mut self.draft);
        }
        self.cancel_capture();
    }
    pub fn defaults(&mut self) {
        self.page.reset(&mut self.draft);
        self.cancel_capture();
    }
    pub fn error(&self, text: &str) {
        set_text(self.status, text);
    }
    pub fn capture(&self) {
        CAPTURING.with(|flag| flag.set(true));
        set_text(self.shortcut, "Press keys…");
        self.error("Ctrl / Alt / Shift / Win + a key");
        unsafe {
            let _ = SetFocus(Some(self.shortcut));
        }
    }
    pub fn cancel_capture(&self) {
        CAPTURING.with(|flag| flag.set(false));
        self.update();
        self.error("");
    }
}
impl Drop for SettingsWindow {
    fn drop(&mut self) {
        CAPTURING.with(|flag| flag.set(false));
        SETTINGS.with(|slot| slot.set(HWND::default()));
    }
}

impl SettingsWindow {
    pub fn reflow(&mut self) -> Result<()> {
        unsafe {
            let scale = GetDpiForWindow(self.window.0) as f32 / 96.;
            panel::round_size(self.window.0, scale, 320., 340.)?;
            for (id, x, y, w, h) in [
                (11, 20., 284., 180., 36.),
                (12, 212., 284., 88., 36.),
                (13, 20., 94., 280., 34.),
                (14, 20., 164., 280., 34.),
                (15, 230., 210., 70., 32.),
                (16, 274., 20., 26., 26.),
            ] {
                if let Ok(child) = GetDlgItem(Some(self.window.0), id) {
                    let rect = panel::rect(scale, x, y, w, h);
                    SetWindowPos(
                        child,
                        None,
                        rect.left,
                        rect.top,
                        rect.right - rect.left,
                        rect.bottom - rect.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    )?;
                }
            }
            let rect = panel::rect(scale, 20., 248., 280., 22.);
            SetWindowPos(
                self.status,
                None,
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )?;
            let font = panel::Font::status(scale)?;
            SendMessageW(
                self.status,
                WM_SETFONT,
                Some(WPARAM(font.0.0 as usize)),
                Some(LPARAM(1)),
            );
            self._font = font;
        }
        Ok(())
    }
}
