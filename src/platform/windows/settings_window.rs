use super::{CAPTURING, SETTINGS, Window, create_window, locale, make_button, panel, set_text};
use crate::shared::{
    language::Text,
    settings::{Settings, SettingsPage},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::SetFocus, WindowsAndMessaging::*},
    },
    core::{Result, w},
};
pub const WIDTH: f32 = 360.0;
pub fn option_y(index: usize) -> f32 {
    214.0 + index as f32 * 68.0
}
thread_local! {static MAX_HEIGHT: std::cell::Cell<f32> = const {std::cell::Cell::new(700.0)};}
pub fn help_y(page: SettingsPage) -> f32 {
    option_y(page.options.len()) + 8.0
}
pub fn height(page: SettingsPage) -> f32 {
    (help_y(page) + 288.0).min(MAX_HEIGHT.with(|h| h.get()))
}
pub fn footer_y(page: SettingsPage) -> f32 {
    height(page) - 56.0
}
fn help_height(page: SettingsPage) -> f32 {
    (footer_y(page) - help_y(page) - 36.0).max(24.0)
}
fn work_area(hwnd: HWND, scale: f32) -> RECT {
    // SAFETY: initialized MONITORINFO is borrowed only for the synchronous call.
    unsafe {
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info).as_bool() {
            MAX_HEIGHT
                .with(|h| h.set((info.rcWork.bottom - info.rcWork.top) as f32 / scale - 24.0));
            info.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            }
        }
    }
}
pub fn controls(page: SettingsPage) -> Vec<(i32, f32, f32, f32, f32)> {
    let mut items = vec![
        (13, 20.0, 90.0, 320.0, 34.0),
        (17, 20.0, 162.0, 320.0, 34.0),
        (11, 20.0, footer_y(page), 180.0, 36.0),
        (12, 212.0, footer_y(page), 128.0, 36.0),
        (16, 314.0, 20.0, 26.0, 26.0),
    ];
    for i in 0..page.options.len() {
        items.push((14 + i as i32, 20.0, option_y(i) + 24.0, 320.0, 34.0));
    }
    items
}
pub struct SettingsWindow {
    pub window: Window,
    pub draft: Settings,
    pub page: SettingsPage,
    shortcut: HWND,
    language: HWND,
    options: Vec<HWND>,
    status: HWND,
    help: HWND,
    _font: panel::Font,
}
impl SettingsWindow {
    pub fn new(control: HWND, settings: Settings, page: SettingsPage) -> Result<Self> {
        // SAFETY: all controls and their font are owned on this UI thread.
        unsafe {
            panel::set_settings_page(page);
            let scale = GetDpiForWindow(control) as f32 / 96.0;
            let mut bounds = RECT::default();
            GetWindowRect(control, &mut bounds)?;
            if IsIconic(control).as_bool() {
                bounds.left = 120;
                bounds.top = 120;
            }
            let work = work_area(control, scale);
            bounds.left = bounds.left.clamp(
                work.left,
                (work.right - (WIDTH * scale) as i32).max(work.left),
            );
            bounds.top = bounds.top.clamp(
                work.top,
                (work.bottom - (height(page) * scale) as i32).max(work.top),
            );
            bounds.right = bounds.left + (WIDTH * scale) as i32;
            bounds.bottom = bounds.top + (height(page) * scale) as i32;
            let window = create_window(
                w!("DeskPlay Settings"),
                WS_POPUP | WS_SYSMENU | WS_CLIPCHILDREN,
                WS_EX_TOOLWINDOW,
                bounds,
            )?;
            SETTINGS.with(|s| s.set(window.0));
            panel::round_size(window.0, scale, WIDTH, height(page))?;
            for (id, x, y, w, h) in controls(page) {
                make_button(
                    window.0,
                    id as usize,
                    w!(""),
                    panel::rect(scale, x, y, w, h),
                )?;
            }
            let shortcut = GetDlgItem(Some(window.0), 13)?;
            let language = GetDlgItem(Some(window.0), 17)?;
            let options = (0..page.options.len())
                .map(|i| GetDlgItem(Some(window.0), 14 + i as i32))
                .collect::<Result<Vec<_>>>()?;
            let status = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!(""),
                WS_CHILD | WS_VISIBLE,
                (20.0 * scale) as i32,
                ((footer_y(page) - 28.0) * scale) as i32,
                (320.0 * scale) as i32,
                (24.0 * scale) as i32,
                Some(window.0),
                None,
                Some(GetModuleHandleW(None)?.into()),
                None,
            )?;
            let help = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("EDIT"),
                w!(""),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_VSCROLL
                    | WS_TABSTOP
                    | WINDOW_STYLE((ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32),
                (20.0 * scale) as i32,
                (help_y(page) * scale) as i32,
                (320.0 * scale) as i32,
                (help_height(page) * scale) as i32,
                Some(window.0),
                Some(HMENU(18_usize as *mut _)),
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
            SendMessageW(
                help,
                WM_SETFONT,
                Some(WPARAM(font.0.0 as usize)),
                Some(LPARAM(1)),
            );
            let form = Self {
                window,
                draft: settings,
                page,
                shortcut,
                language,
                options,
                status,
                help,
                _font: font,
            };
            form.update();
            let _ = ShowWindow(form.window.0, SW_SHOW);
            let _ = SetForegroundWindow(form.window.0);
            Ok(form)
        }
    }
    pub fn update(&self) {
        let language = locale::current();
        set_text(
            self.window.0,
            &format!(
                "{} · {}",
                language.game_name(self.page.title),
                language.text(Text::Settings)
            ),
        );
        set_text(self.shortcut, &self.draft.shortcut.label());
        set_text(self.language, self.draft.language.label(language));
        let copy = if let Some(key) = self.page.help {
            format!(
                "{}\r\n\r\n{}",
                language.text(key),
                language.text(Text::CommonHelp)
            )
        } else {
            language.text(Text::CommonHelp).into()
        };
        set_text(self.help, &copy);
        for (option, &hwnd) in self.page.options.iter().zip(&self.options) {
            set_text(hwnd, option.value(self.draft, language));
        }
        for (id, key) in [(11, Text::Save), (12, Text::Defaults), (16, Text::Close)] {
            if let Ok(child) = unsafe { GetDlgItem(Some(self.window.0), id) } {
                set_text(child, language.text(key));
            }
        }
        unsafe {
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(self.window.0), None, false);
        }
    }
    pub fn toggle(&mut self, index: usize) {
        if let Some(option) = self.page.options.get(index) {
            option.toggle(&mut self.draft);
        }
        self.cancel_capture();
    }
    pub fn cycle_language(&mut self) {
        self.draft.language = self.draft.language.next();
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
        CAPTURING.with(|v| v.set(true));
        set_text(self.shortcut, locale::current().text(Text::PressKeys));
        self.error(locale::current().text(Text::ShortcutHint));
        unsafe {
            let _ = SetFocus(Some(self.shortcut));
        }
    }
    pub fn cancel_capture(&self) {
        CAPTURING.with(|v| v.set(false));
        self.update();
        self.error("");
    }
    pub fn reflow(&mut self) -> Result<()> {
        unsafe {
            let scale = GetDpiForWindow(self.window.0) as f32 / 96.0;
            work_area(self.window.0, scale);
            panel::round_size(self.window.0, scale, WIDTH, height(self.page))?;
            let r = panel::rect(
                scale,
                20.0,
                help_y(self.page),
                320.0,
                help_height(self.page),
            );
            SetWindowPos(
                self.help,
                None,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )?;
            for (id, x, y, w, h) in controls(self.page) {
                if let Ok(child) = GetDlgItem(Some(self.window.0), id) {
                    let r = panel::rect(scale, x, y, w, h);
                    SetWindowPos(
                        child,
                        None,
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    )?;
                }
            }
            let r = panel::rect(scale, 20.0, footer_y(self.page) - 28.0, 320.0, 24.0);
            SetWindowPos(
                self.status,
                None,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )?;
            let font = panel::Font::status(scale)?;
            SendMessageW(
                self.status,
                WM_SETFONT,
                Some(WPARAM(font.0.0 as usize)),
                Some(LPARAM(1)),
            );
            SendMessageW(
                self.help,
                WM_SETFONT,
                Some(WPARAM(font.0.0 as usize)),
                Some(LPARAM(1)),
            );
            self._font = font;
        }
        Ok(())
    }
}
impl Drop for SettingsWindow {
    fn drop(&mut self) {
        CAPTURING.with(|v| v.set(false));
        SETTINGS.with(|v| v.set(HWND::default()));
    }
}
