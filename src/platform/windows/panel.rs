use super::renderer::Surface;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Controls::*, HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
    },
    core::{Result, w},
};

pub const WIDTH: f32 = 380.0;
pub const HEIGHT: f32 = 264.0;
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

fn content(dc: HDC, scale: f32) {
    background(dc, (WIDTH * scale) as i32, (HEIGHT * scale) as i32);
    rounded(
        dc,
        rect(scale, 0.0, 0.0, WIDTH, HEIGHT),
        (24.0 * scale) as i32,
        BACKGROUND,
        0x303034,
    );
    text(
        dc,
        "DeskPlay",
        rect(scale, 28.0, 23.0, 250.0, 30.0),
        22.0,
        scale,
        0xf4f4f5,
        false,
    );
    rounded(
        dc,
        rect(scale, 28.0, 87.0, 48.0, 48.0),
        (16.0 * scale) as i32,
        0x29211d,
        0x392b23,
    );
    rounded(
        dc,
        rect(scale, 42.0, 101.0, 20.0, 20.0),
        (10.0 * scale) as i32,
        0xe9a66c,
        0xe9a66c,
    );
    text(
        dc,
        "IconHoop",
        rect(scale, 90.0, 85.0, 200.0, 28.0),
        18.0,
        scale,
        0xeeeeef,
        false,
    );
    text(
        dc,
        "Take a shot.",
        rect(scale, 90.0, 113.0, 200.0, 20.0),
        12.0,
        scale,
        0x939398,
        false,
    );
    text(
        dc,
        "Ctrl + Alt + H",
        rect(scale, 250.0, 225.0, 105.0, 20.0),
        11.0,
        scale,
        0x74747c,
        true,
    );
}

pub fn paint(hwnd: HWND) {
    // SAFETY: BeginPaint/EndPaint bracket the borrowed paint DC. Offscreen composition
    // prevents the black background and foreground text from appearing in separate frames.
    unsafe {
        let mut paint = PAINTSTRUCT::default();
        let dc = BeginPaint(hwnd, &mut paint);
        let scale = GetDpiForWindow(hwnd) as f32 / 96.0;
        if let Ok(surface) = Surface::new(
            (WIDTH * scale).round() as i32,
            (HEIGHT * scale).round() as i32,
        ) {
            content(surface.dc, scale);
            let _ = BitBlt(
                dc,
                0,
                0,
                (WIDTH * scale) as i32,
                (HEIGHT * scale) as i32,
                Some(surface.dc),
                0,
                0,
                SRCCOPY,
            );
        }
        let _ = EndPaint(hwnd, &paint);
    }
}

fn button(dc: HDC, id: u32, bounds: RECT, scale: f32, pressed: bool, focused: bool, hovered: bool) {
    let width = bounds.right - bounds.left;
    let height = bounds.bottom - bounds.top;
    background(dc, width, height);
    let (fill, ink) = match id {
        1 => (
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
            1 => "Play",
            2 => "Hide",
            _ => "×",
        },
        bounds,
        if id == 3 { 19.0 } else { 14.0 },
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
            button(
                surface.dc,
                item.CtlID,
                item.rcItem,
                scale,
                item.itemState.0 & ODS_SELECTED.0 != 0,
                item.itemState.0 & ODS_FOCUS.0 != 0,
                GetWindowLongPtrW(item.hwndItem, GWLP_USERDATA) != 0,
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
    unsafe {
        let region = CreateRoundRectRgn(
            0,
            0,
            (WIDTH * scale).round() as i32 + 1,
            (HEIGHT * scale).round() as i32 + 1,
            (48.0 * scale) as i32,
            (48.0 * scale) as i32,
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
    let scale = 2.0;
    let mut surface = Surface::new((WIDTH * scale) as i32, (HEIGHT * scale) as i32).unwrap();
    content(surface.dc, scale);
    for (id, bounds) in [
        (1, rect(scale, 28.0, 164.0, 212.0, 44.0)),
        (2, rect(scale, 252.0, 164.0, 100.0, 44.0)),
        (3, rect(scale, 322.0, 24.0, 30.0, 30.0)),
    ] {
        let layer = Surface::new(bounds.right - bounds.left, bounds.bottom - bounds.top).unwrap();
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
            false,
            false,
            false,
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
    text(
        surface.dc,
        "Ready",
        rect(scale, 28.0, 225.0, 200.0, 20.0),
        11.0,
        scale,
        0x939398,
        false,
    );
    surface.save_bmp("target/panel-preview.bmp").unwrap();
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
