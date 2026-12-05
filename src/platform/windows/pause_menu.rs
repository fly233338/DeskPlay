use super::{Window, create_window, locale, make_button, panel, set_text};
use crate::shared::language::{Language, Text};
use windows::{
    Win32::{Foundation::*, Graphics::Gdi::InvalidateRect, UI::WindowsAndMessaging::*},
    core::{Result, w},
};
/// A small independent native window; no full-desktop input surface is created.
pub(super) struct PauseMenu {
    pub window: Window,
    shown: bool,
    layout: Option<(i32, i32, u32, bool)>,
    labels_language: std::cell::Cell<Option<Language>>,
}
impl PauseMenu {
    pub fn new() -> Result<Self> {
        let window = create_window(
            w!("DeskPlay Pause"),
            WS_POPUP | WS_CLIPCHILDREN,
            WS_EX_TOOLWINDOW,
            RECT {
                right: 28,
                bottom: 28,
                ..Default::default()
            },
        )?;
        super::PAUSE_WINDOW.with(|h| h.set(window.0));
        for id in 200..=204 {
            make_button(
                window.0,
                id,
                w!(""),
                RECT {
                    right: 28,
                    bottom: 28,
                    ..Default::default()
                },
            )?;
        }
        Ok(Self {
            window,
            shown: false,
            layout: None,
            labels_language: std::cell::Cell::new(None),
        })
    }
    pub fn show(&mut self, x: i32, y: i32, scale: f32, expanded: bool) -> Result<()> {
        let layout = (x, y, scale.to_bits(), expanded);
        if self.layout != Some(layout) {
            let (width, height) = if expanded {
                (180.0, 196.0)
            } else {
                (28.0, 28.0)
            };
            unsafe {
                SetWindowPos(
                    self.window.0,
                    None,
                    x,
                    y,
                    (width * scale) as i32,
                    (height * scale) as i32,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                )?;
            }
            panel::round_size(self.window.0, scale, width, height)?;
            for id in 200..=204 {
                let bounds = if id == 200 {
                    panel::rect(scale, 0.0, 0.0, 28.0, 28.0)
                } else {
                    panel::rect(scale, 8.0, 36.0 + (id - 201) as f32 * 38.0, 164.0, 32.0)
                };
                unsafe {
                    let child = GetDlgItem(Some(self.window.0), id)?;
                    SetWindowPos(
                        child,
                        None,
                        bounds.left,
                        bounds.top,
                        bounds.right - bounds.left,
                        bounds.bottom - bounds.top,
                        SWP_NOACTIVATE | SWP_NOZORDER,
                    )?;
                    let _ = ShowWindow(
                        child,
                        if id == 200 || expanded {
                            SW_SHOWNA
                        } else {
                            SW_HIDE
                        },
                    );
                }
            }
            self.layout = Some(layout);
        }
        self.refresh();
        if !self.shown
            || unsafe {
                !IsWindowVisible(self.window.0).as_bool() || IsIconic(self.window.0).as_bool()
            }
        {
            unsafe {
                let _ = ShowWindow(self.window.0, SW_SHOWNOACTIVATE);
            }
            self.shown = true;
        }
        Ok(())
    }
    fn labels(&self) {
        for (id, key) in [
            (200, Text::Settings),
            (201, Text::Continue),
            (202, Text::Settings),
            (203, Text::Restart),
            (204, Text::Hide),
        ] {
            if let Ok(hwnd) = unsafe { GetDlgItem(Some(self.window.0), id) } {
                set_text(hwnd, locale::current().text(key));
            }
        }
    }
    pub fn hide(&mut self) {
        if self.shown {
            unsafe {
                let _ = ShowWindow(self.window.0, SW_HIDE);
            }
            self.shown = false;
        }
    }
    pub fn paint(hwnd: HWND) {
        panel::paint_pause(hwnd);
    }
    pub fn refresh(&self) {
        if self.labels_language.replace(Some(locale::current())) == Some(locale::current()) {
            return;
        }
        self.labels();
        unsafe {
            let _ = InvalidateRect(Some(self.window.0), None, false);
        }
    }
}
impl Drop for PauseMenu {
    fn drop(&mut self) {
        super::PAUSE_WINDOW.with(|h| h.set(HWND::default()));
    }
}
