use super::renderer::Surface;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Controls::*, HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
    },
    core::{Result, w},
};

pub const WIDTH: f32 = 320.0;
pub const HEIGHT: f32 = 232.0;
const BACKGROUND: u32 = 0x111113;

fn rgb(color: u32) -> COLORREF {
    COLORREF(((color >> 16) & 255) | (color & 0xff00) | ((color & 255) << 16))
}

pub fn rect(scale: f32, x: f32, y: f32, width: f32, height: f32) -> RECT {
    RECT {
        left: (x * scale).round() as i32,
        top: (y * scale).round() as i32,
        right: ((x + width) * scale).round() as i32,
        bottom: ((y + height) * scale).round() as i32,
    }
}

fn rounded(dc: HDC, bounds: RECT, radius: i32, fill: u32, border: u32) {
    // SAFETY: temporary GDI objects are restored before destruction; DC is borrowed.
    unsafe {
        let brush = CreateSolidBrush(rgb(fill));
        let pen = CreatePen(PS_SOLID, 1, rgb(border));
        let old_brush = SelectObject(dc, brush.into());
        let old_pen = SelectObject(dc, pen.into());
        let _ = RoundRect(
            dc,
            bounds.left,
            bounds.top,
            bounds.right,
            bounds.bottom,
            radius * 2,
            radius * 2,
        );
        SelectObject(dc, old_pen);
        SelectObject(dc, old_brush);
        let _ = DeleteObject(pen.into());
        let _ = DeleteObject(brush.into());
    }
}

fn text(dc: HDC, value: &str, mut bounds: RECT, size: f32, scale: f32, color: u32, centered: bool) {
    unsafe {
        let font = CreateFontW(
            -(size * scale).round() as i32,
            0,
            0,
            0,
            if size >= 14.0 { 600 } else { 400 },
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            w!("Segoe UI"),
        );
        let previous = SelectObject(dc, font.into());
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, rgb(color));
        let mut value: Vec<_> = value.encode_utf16().collect();
        DrawTextW(
            dc,
            &mut value,
            &mut bounds,
            DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | if centered { DT_CENTER } else { DT_LEFT },
        );
        SelectObject(dc, previous);
        let _ = DeleteObject(font.into());
    }
}

fn background(dc: HDC, width: i32, height: i32) {
    unsafe {
        let brush = CreateSolidBrush(rgb(BACKGROUND));
        FillRect(
            dc,
            &RECT {
                left: 0,
                top: 0,
                right: width,
                bottom: height,
            },
            brush,
        );
        let _ = DeleteObject(brush.into());
    }
}

thread_local! { static SHORTCUT: std::cell::RefCell<String> = std::cell::RefCell::new("Ctrl+Alt+Z".into()); }
pub fn set_shortcut(value: &str) {
    SHORTCUT.with_borrow_mut(|s| *s = value.to_owned());
}
thread_local! { static GAME: std::cell::RefCell<(String,String)> = std::cell::RefCell::new(("Basketball".into(),"Take a shot.".into())); }
pub fn set_game(name: &str, hint: &str) {
    GAME.with_borrow_mut(|g| *g = (name.into(), hint.into()));
}
fn content(dc: HDC, scale: f32) {
    let (name, hint) = GAME.with_borrow(Clone::clone);
    background(dc, (WIDTH * scale) as i32, (HEIGHT * scale) as i32);
    rounded(
        dc,
        rect(scale, 0.0, 0.0, WIDTH, HEIGHT),
        (20.0 * scale) as i32,
        BACKGROUND,
        0x303034,
    );
    text(
        dc,
        "DeskPlay",
        rect(scale, 20.0, 18.0, 180.0, 28.0),
        20.0,
        scale,
        0xf4f4f5,
        false,
    );
    text(
        dc,
        &name,
        rect(scale, 70.0, 78.0, 180.0, 28.0),
        17.0,
        scale,
        0xeeeeef,
        true,
    );
    text(
        dc,
        &hint,
        rect(scale, 70.0, 107.0, 180.0, 20.0),
        11.0,
        scale,
        0x939398,
        true,
    );
    SHORTCUT.with_borrow(|value| {
        text(
            dc,
            value,
            rect(scale, 161.0, 202.0, 141.0, 20.0),
            10.0,
            scale,
            0x74747c,
            true,
        )
    });
}
thread_local! { static SETTINGS_PAGE: std::cell::Cell<crate::shared::settings::SettingsPage> = const { std::cell::Cell::new(crate::shared::settings::SettingsPage{title:"Settings",options:&[]}) }; }
pub fn set_settings_page(page: crate::shared::settings::SettingsPage) {
    SETTINGS_PAGE.with(|p| p.set(page));
}
fn settings_content(dc: HDC, scale: f32) {
    let page = SETTINGS_PAGE.with(|p| p.get());
    background(dc, (320.0 * scale) as i32, (340.0 * scale) as i32);
    rounded(
        dc,
        rect(scale, 0.0, 0.0, 320.0, 340.0),
        (20.0 * scale) as i32,
        BACKGROUND,
        0x303034,
    );
    text(
        dc,
        page.title,
        rect(scale, 20.0, 18.0, 200.0, 28.0),
        20.0,
        scale,
        0xf4f4f5,
        false,
    );
    for (label, y) in std::iter::once(("Shortcut", 66.0)).chain(
        page.options
            .iter()
            .enumerate()
            .map(|(i, o)| (o.label(), if i == 0 { 136.0 } else { 213.0 })),
    ) {
        text(
            dc,
            label,
            rect(scale, 20.0, y, 200.0, 22.0),
            12.0,
            scale,
            0x939398,
            false,
        );
    }
}
pub fn paint_settings(hwnd: HWND) {
    paint_with(hwnd, true);
}
pub fn paint(hwnd: HWND) {
    paint_with(hwnd, false);
}
fn paint_with(hwnd: HWND, settings: bool) {
    // Buffer the complete paint to avoid background/text flashing.
    unsafe {
        let mut paint = PAINTSTRUCT::default();
        let dc = BeginPaint(hwnd, &mut paint);
        let scale = GetDpiForWindow(hwnd) as f32 / 96.0;
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);
        if let Ok(surface) = Surface::new(client.right.max(1), client.bottom.max(1)) {
            if settings {
                settings_content(surface.dc, scale);
            } else {
                content(surface.dc, scale);
            }
            let _ = BitBlt(
                dc,
                0,
                0,
                client.right,
                client.bottom,
                Some(surface.dc),
                0,
                0,
                SRCCOPY,
            );
        }
        let _ = EndPaint(hwnd, &paint);
    }
}

fn button(dc: HDC, id: u32, bounds: RECT, scale: f32, label: &str, state: u32) {
    let (pressed, focused, hovered) = (state & 1 != 0, state & 2 != 0, state & 4 != 0);
    let width = bounds.right - bounds.left;
    let height = bounds.bottom - bounds.top;
    background(dc, width, height);
    let (fill, ink) = match id {
        1 | 11 => (
            if pressed {
                0xc7c7ca
            } else if hovered {
                0xffffff
            } else {
                0xefeff1
            },
            0x151517,
        ),
        _ => (
            if pressed {
                0x39393e
            } else if hovered {
                0x303035
            } else {
                0x222226
            },
            0xc9c9ce,
        ),
    };
    rounded(
        dc,
        bounds,
        (14.0 * scale) as i32,
        fill,
        if focused { 0xe9a66c } else { fill },
    );
    text(
        dc,
        match id {
            3 | 16 => "×",
            4 => "‹",
            5 => "›",
            6 => "⚙",
            _ => label,
        },
        bounds,
        if matches!(id, 3..=6 | 16) { 18.0 } else { 13.0 },
        scale,
        ink,
        true,
    );
}

pub unsafe fn draw_button(item: &DRAWITEMSTRUCT) {
    // SAFETY: DRAWITEMSTRUCT is borrowed only during WM_DRAWITEM; its DC is valid then.
    unsafe {
        let scale = GetDpiForWindow(item.hwndItem) as f32 / 96.0;
        let width = item.rcItem.right - item.rcItem.left;
        let height = item.rcItem.bottom - item.rcItem.top;
        if let Ok(surface) = Surface::new(width, height) {
            let mut label = [0u16; 80];
            let length = GetWindowTextW(item.hwndItem, &mut label);
            button(
                surface.dc,
                item.CtlID,
                item.rcItem,
                scale,
                &String::from_utf16_lossy(&label[..length as usize]),
                u32::from(item.itemState.0 & ODS_SELECTED.0 != 0)
                    | u32::from(item.itemState.0 & ODS_FOCUS.0 != 0) << 1
                    | u32::from(GetWindowLongPtrW(item.hwndItem, GWLP_USERDATA) != 0) << 2,
            );
            let _ = BitBlt(
                item.hDC,
                0,
                0,
                width,
                height,
                Some(surface.dc),
                0,
                0,
                SRCCOPY,
            );
        }
    }
}

pub fn style_status(dc: HDC) -> LRESULT {
    unsafe {
        SetTextColor(dc, rgb(0x939398));
        SetBkColor(dc, rgb(BACKGROUND));
        SetBkMode(dc, OPAQUE);
        SetDCBrushColor(dc, rgb(BACKGROUND));
    }
    // A borrowed stock brush clears old status text without a separately owned allocation.
    LRESULT(unsafe { GetStockObject(DC_BRUSH) }.0 as isize)
}

pub fn round_window(hwnd: HWND, scale: f32) -> Result<()> {
    round_size(hwnd, scale, WIDTH, HEIGHT)
}
pub fn round_size(hwnd: HWND, scale: f32, width: f32, height: f32) -> Result<()> {
    unsafe {
        let region = CreateRoundRectRgn(
            0,
            0,
            (width * scale).round() as i32 + 1,
            (height * scale).round() as i32 + 1,
            (40.0 * scale) as i32,
            (40.0 * scale) as i32,
        );
        if SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(region.into());
            return Err(windows::core::Error::from_thread());
        }
        // Windows owns region after successful SetWindowRgn.
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn export_panel_preview() {
    use crate::shared::settings::{SettingOption::*, Settings, SettingsPage};
    for page in [
        None,
        Some(SettingsPage {
            title: "Basketball",
            options: &[BasketballObject, BasketballAim],
        }),
        Some(SettingsPage {
            title: "Snooker",
            options: &[SnookerAim, SnookerPenalty],
        }),
        Some(SettingsPage {
            title: "Curling",
            options: &[CurlingSensitivity],
        }),
    ] {
        let settings = page.is_some();
        if let Some(page) = page {
            set_settings_page(page);
        }
        let scale = 2.0;
        let height = if settings { 340.0 } else { HEIGHT };
        let mut surface = Surface::new((WIDTH * scale) as i32, (height * scale) as i32).unwrap();
        if settings {
            settings_content(surface.dc, scale);
        } else {
            content(surface.dc, scale);
        }
        let mut buttons = if settings {
            vec![
                (11, "Save", 20., 284., 180., 36.),
                (12, "Defaults", 212., 284., 88., 36.),
                (13, "Ctrl+Alt+Z", 20., 94., 280., 34.),
                (14, "Desktop icons", 20., 164., 280., 34.),
                (15, "On", 230., 210., 70., 32.),
                (16, "", 274., 20., 26., 26.),
            ]
        } else {
            vec![
                (1, "Play", 20., 152., 190., 38.),
                (2, "Hide", 220., 152., 80., 38.),
                (3, "", 274., 20., 26., 26.),
                (6, "", 240., 20., 26., 26.),
                (4, "", 24., 86., 28., 28.),
                (5, "", 268., 86., 28., 28.),
            ]
        };
        if let Some(page) = page {
            buttons.retain(|(id, _, _, _, _, _)| *id != 15 || page.options.len() > 1);
            for (id, label, _, _, _, _) in &mut buttons {
                if *id == 14 || *id == 15 {
                    *label = page.options[(*id - 14) as usize].value(Settings::default());
                }
            }
        }
        for (id, label, x, y, w, h) in buttons {
            let bounds = rect(scale, x, y, w, h);
            let layer =
                Surface::new(bounds.right - bounds.left, bounds.bottom - bounds.top).unwrap();
            button(
                layer.dc,
                id,
                RECT {
                    left: 0,
                    top: 0,
                    right: bounds.right - bounds.left,
                    bottom: bounds.bottom - bounds.top,
                },
                scale,
                label,
                0,
            );
            unsafe {
                BitBlt(
                    surface.dc,
                    bounds.left,
                    bounds.top,
                    bounds.right - bounds.left,
                    bounds.bottom - bounds.top,
                    Some(layer.dc),
                    0,
                    0,
                    SRCCOPY,
                )
                .unwrap();
            }
        }
        let path = if let Some(page) = page {
            format!("target/settings-{}.bmp", page.title.to_lowercase())
        } else {
            "target/panel-preview.bmp".into()
        };
        surface.save_bmp(&path).unwrap();
    }
}

// Native buttons keep keyboard navigation and accessibility; only their paint is customized.
pub unsafe extern "system" fn button_proc(
    hwnd: HWND,
    message: u32,
    wp: WPARAM,
    lp: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    use windows::Win32::UI::{Input::KeyboardAndMouse::*, Shell::DefSubclassProc};
    unsafe {
        if GetDlgCtrlID(hwnd) == 13 && super::CAPTURING.with(|flag| flag.get()) {
            if message == WM_KEYDOWN || message == WM_SYSKEYDOWN {
                if wp.0 == VK_ESCAPE.0 as usize {
                    super::enqueue(super::NativeEvent::CancelShortcut);
                    return LRESULT(0);
                }
                let mut modifiers = 0;
                for (key, flag) in [
                    (VK_CONTROL, 2),
                    (VK_MENU, 1),
                    (VK_SHIFT, 4),
                    (VK_LWIN, 8),
                    (VK_RWIN, 8),
                ] {
                    if GetKeyState(key.0 as i32) < 0 {
                        modifiers |= flag;
                    }
                }
                let shortcut = crate::shared::settings::Shortcut {
                    modifiers,
                    key: wp.0 as u32,
                };
                if shortcut.valid() {
                    super::enqueue(super::NativeEvent::Shortcut(shortcut));
                }
                return LRESULT(0);
            }
            if message == WM_KILLFOCUS {
                super::enqueue(super::NativeEvent::CancelShortcut);
            }
        }
        match message {
            WM_MOUSEMOVE if GetWindowLongPtrW(hwnd, GWLP_USERDATA) == 0 => {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 1);
                let mut tracking = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tracking);
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            WM_MOUSELEAVE => {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, message, wp, lp)
    }
}

pub struct Font(pub HFONT);
impl Font {
    pub fn status(scale: f32) -> Result<Self> {
        let handle = unsafe {
            CreateFontW(
                -(11.0 * scale).round() as i32,
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                0,
                w!("Segoe UI"),
            )
        };
        if handle.is_invalid() {
            return Err(windows::core::Error::from_thread());
        }
        Ok(Self(handle))
    }
}
impl Drop for Font {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.0.into());
        }
    }
}
