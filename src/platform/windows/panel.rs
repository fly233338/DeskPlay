use super::renderer::Surface;
use super::{locale, settings_window};
use crate::shared::language::{GAME_HINTS, GAME_NAMES, Text};
use std::time::Instant;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Controls::*, HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
    },
    core::{BOOL, Result},
};

pub const WIDTH: f32 = 320.0;
pub const HEIGHT: f32 = 252.0;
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
            super::renderer::font_face(),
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
    invalidate();
}
thread_local! {static RUNNING:std::cell::Cell<Option<usize>>=const {std::cell::Cell::new(None)};}
pub fn running() -> Option<usize> {
    RUNNING.with(|v| v.get())
}
pub fn set_running(index: Option<usize>) {
    if RUNNING.with(|v| v.replace(index)) != index {
        invalidate();
    }
}
pub fn paint_pause(hwnd: HWND) {
    // SAFETY: the native callback owns this HWND and the paint DC is scoped here.
    unsafe {
        let mut paint = PAINTSTRUCT::default();
        let dc = BeginPaint(hwnd, &mut paint);
        let mut bounds = RECT::default();
        let _ = GetClientRect(hwnd, &mut bounds);
        let scale = GetDpiForWindow(hwnd) as f32 / 96.0;
        if let Ok(surface) = Surface::new(bounds.right.max(1), bounds.bottom.max(1)) {
            background(surface.dc, bounds.right, bounds.bottom);
            rounded(
                surface.dc,
                bounds,
                (12.0 * scale) as i32,
                BACKGROUND,
                BACKGROUND,
            );
            let _ = BitBlt(
                dc,
                0,
                0,
                bounds.right,
                bounds.bottom,
                Some(surface.dc),
                0,
                0,
                SRCCOPY,
            );
        }
        let _ = EndPaint(hwnd, &paint);
    }
}
pub const ANIMATION_TIMER: usize = 3;
#[derive(Default)]
struct Carousel {
    current: usize,
    from: usize,
    direction: i32,
    started: Option<Instant>,
    queued: Option<i32>,
    scale: f32,
    base: Option<Surface>,
    old_card: Option<Surface>,
    card: Option<Surface>,
    frame: Option<Surface>,
}
impl Carousel {
    fn queue(&mut self, direction: i32) -> bool {
        if self.started.is_some() {
            self.queued = Some(direction.signum());
            true
        } else {
            false
        }
    }
    fn progress(&self, now: Instant) -> f32 {
        self.started
            .map_or(1.0, |t| {
                now.saturating_duration_since(t).as_secs_f32() / 0.24
            })
            .min(1.0)
    }
    fn finish(&mut self) -> Option<i32> {
        self.started = None;
        self.old_card = None;
        self.queued.take()
    }
    fn invalidate(&mut self) {
        self.base = None;
        self.card = None;
        self.old_card = None;
        self.frame = None;
    }
}
thread_local! {static CAROUSEL:std::cell::RefCell<Carousel>=std::cell::RefCell::new(Carousel::default());}
pub fn queue(direction: i32) -> bool {
    CAROUSEL.with_borrow_mut(|s| s.queue(direction))
}
pub fn invalidate() {
    CAROUSEL.with_borrow_mut(Carousel::invalidate);
}
pub fn settle(hwnd: HWND) {
    CAROUSEL.with_borrow_mut(|s| {
        s.finish();
    });
    // SAFETY: timer and paint target are UI-thread owned.
    unsafe {
        let _ = KillTimer(Some(hwnd), ANIMATION_TIMER);
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}
pub fn set_game(hwnd: HWND, index: usize, direction: i32) {
    let mut allowed = BOOL(0);
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes a BOOL into this valid local variable.
    let animate = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&mut allowed as *mut BOOL).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
            && allowed.as_bool()
            && IsWindowVisible(hwnd).as_bool()
            && !IsIconic(hwnd).as_bool()
    };
    CAROUSEL.with_borrow_mut(|s| {
        s.from = s.current;
        s.current = index;
        s.direction = direction.signum();
        s.old_card = s.card.take();
        s.started = animate.then(Instant::now);
        if !animate {
            s.finish();
        }
    });
    unsafe {
        if animate && SetTimer(Some(hwnd), ANIMATION_TIMER, 16, None) == 0 {
            settle(hwnd);
        }
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}
pub fn tick(hwnd: HWND) -> Option<i32> {
    let next = CAROUSEL.with_borrow_mut(|s| {
        if s.progress(Instant::now()) >= 1.0 {
            s.finish()
        } else {
            None
        }
    });
    let active = CAROUSEL.with_borrow(|s| s.started.is_some());
    unsafe {
        if !active {
            let _ = KillTimer(Some(hwnd), ANIMATION_TIMER);
        }
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
    next
}
fn card(index: usize, scale: f32) -> Result<Surface> {
    let surface = Surface::new(
        (208.0 * scale).round() as i32,
        (66.0 * scale).round() as i32,
    )?;
    background(surface.dc, surface.size().0, surface.size().1);
    text(
        surface.dc,
        locale::current().game_name(GAME_NAMES[index]),
        rect(scale, 0.0, 5.0, 208.0, 28.0),
        17.0,
        scale,
        0xeeeeef,
        true,
    );
    text(
        surface.dc,
        &if running() == Some(index) {
            format!(
                "{} · {}",
                locale::current().text(GAME_HINTS[index]),
                locale::current().text(Text::Playing)
            )
        } else {
            locale::current().text(GAME_HINTS[index]).into()
        },
        rect(scale, 0.0, 35.0, 208.0, 22.0),
        12.0,
        scale,
        0x939398,
        true,
    );
    Ok(surface)
}
fn content(dc: HDC, scale: f32) {
    CAROUSEL.with_borrow_mut(|state| {
        if state.scale != scale {
            state.scale = scale;
            state.invalidate();
        }
        if state.base.is_none() {
            let Ok(base) = Surface::new((WIDTH * scale) as i32, (HEIGHT * scale) as i32) else {
                return;
            };
            background(base.dc, (WIDTH * scale) as i32, (HEIGHT * scale) as i32);
            rounded(
                base.dc,
                rect(scale, 0.0, 0.0, WIDTH, HEIGHT),
                (20.0 * scale) as i32,
                BACKGROUND,
                0x303034,
            );
            text(
                base.dc,
                "DeskPlay",
                rect(scale, 20.0, 18.0, 180.0, 28.0),
                20.0,
                scale,
                0xf4f4f5,
                false,
            );
            SHORTCUT.with_borrow(|value| {
                text(
                    base.dc,
                    value,
                    rect(scale, 20.0, 226.0, 280.0, 20.0),
                    10.0,
                    scale,
                    0x74747c,
                    true,
                )
            });
            state.base = Some(base);
        }
        unsafe {
            let _ = BitBlt(
                dc,
                0,
                0,
                (WIDTH * scale) as i32,
                (HEIGHT * scale) as i32,
                Some(state.base.as_ref().unwrap().dc),
                0,
                0,
                SRCCOPY,
            );
        }
        if state.card.is_none() {
            state.card = card(state.current, scale).ok();
        }
        let t = state.progress(Instant::now());
        let eased = 1.0 - (1.0 - t).powi(3);
        if state.started.is_some() && state.old_card.is_none() {
            state.old_card = card(state.from, scale).ok();
        }
        // Native clipping keeps animated content out of the fixed arrow buttons.
        unsafe {
            let saved = SaveDC(dc);
            let clip = rect(scale, 56.0, 67.0, 208.0, 66.0);
            IntersectClipRect(dc, clip.left, clip.top, clip.right, clip.bottom);
            for (image, x, zoom, alpha) in [
                (
                    state.old_card.as_ref(),
                    -eased * 208.0 * state.direction as f32,
                    1.0,
                    1.0 - eased,
                ),
                (
                    state.card.as_ref(),
                    (1.0 - eased) * 208.0 * state.direction as f32,
                    0.96 + 0.04 * eased,
                    eased,
                ),
            ] {
                if let Some(image) = image {
                    let (w, h) = image.size();
                    let dw = (w as f32 * zoom).round() as i32;
                    let dh = (h as f32 * zoom).round() as i32;
                    let _ = GdiAlphaBlend(
                        dc,
                        ((56.0 + x) * scale) as i32 + (w - dw) / 2,
                        (67.0 * scale) as i32 + (h - dh) / 2,
                        dw,
                        dh,
                        image.dc,
                        0,
                        0,
                        w,
                        h,
                        BLENDFUNCTION {
                            BlendOp: AC_SRC_OVER as u8,
                            SourceConstantAlpha: (alpha * 255.0).round() as u8,
                            ..Default::default()
                        },
                    );
                }
            }
            let _ = RestoreDC(dc, saved);
        }
        for i in 0..6 {
            let x = 123.0 + i as f32 * 14.0;
            let color = if i == state.current {
                0xe5e5e9
            } else {
                0x49494f
            };
            rounded(
                dc,
                rect(scale, x, 137.0, 5.0, 5.0),
                (3.0 * scale) as i32,
                color,
                color,
            );
        }
    });
}
thread_local! { static SETTINGS_PAGE: std::cell::Cell<crate::shared::settings::SettingsPage> = const { std::cell::Cell::new(crate::shared::settings::SettingsPage{title:"Settings",
help: None,options:&[]}) }; }
pub fn set_settings_page(page: crate::shared::settings::SettingsPage) {
    SETTINGS_PAGE.with(|p| p.set(page));
}
fn settings_content(dc: HDC, scale: f32) {
    let page = SETTINGS_PAGE.with(|p| p.get());
    let language = locale::current();
    background(
        dc,
        (settings_window::WIDTH * scale) as i32,
        (settings_window::height(page) * scale) as i32,
    );
    rounded(
        dc,
        rect(
            scale,
            0.0,
            0.0,
            settings_window::WIDTH,
            settings_window::height(page),
        ),
        (20.0 * scale) as i32,
        BACKGROUND,
        0x303034,
    );
    text(
        dc,
        &format!(
            "{} · {}",
            language.game_name(page.title),
            language.text(Text::Settings)
        ),
        rect(scale, 20.0, 18.0, 286.0, 28.0),
        18.0,
        scale,
        0xf4f4f5,
        false,
    );
    for (label, y) in [
        (language.text(Text::Shortcut), 64.0),
        (language.text(Text::Language), 136.0),
    ]
    .into_iter()
    .chain(
        page.options
            .iter()
            .enumerate()
            .map(|(i, o)| (o.label(language), settings_window::option_y(i))),
    ) {
        text(
            dc,
            label,
            rect(scale, 20.0, y, 320.0, 22.0),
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
        if settings {
            if let Ok(surface) = Surface::new(client.right.max(1), client.bottom.max(1)) {
                settings_content(surface.dc, scale);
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
        } else {
            let frame = CAROUSEL.with_borrow_mut(|s| s.frame.take());
            let frame = frame
                .filter(|f| f.size() == (client.right.max(1), client.bottom.max(1)))
                .or_else(|| Surface::new(client.right.max(1), client.bottom.max(1)).ok());
            if let Some(frame) = frame {
                content(frame.dc, scale);
                let _ = BitBlt(
                    dc,
                    0,
                    0,
                    client.right,
                    client.bottom,
                    Some(frame.dc),
                    0,
                    0,
                    SRCCOPY,
                );
                CAROUSEL.with_borrow_mut(|s| s.frame = Some(frame));
            }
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
            6 | 200 => "⚙",
            _ => label,
        },
        bounds,
        if matches!(id, 3..=6 | 16 | 200) {
            18.0
        } else {
            13.0
        },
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
    use crate::shared::{
        language::LanguageChoice,
        settings::{SettingOption::*, Settings, SettingsPage},
    };
    for choice in [LanguageChoice::Chinese, LanguageChoice::English] {
        locale::apply(choice);
        invalidate();
        let language = locale::current();
        for scale in [1.0, 1.5, 2.0] {
            for page in [
                None,
                Some(SettingsPage {
                    title: "Basketball",
                    help: Some(crate::shared::language::Text::BasketballHelp),
                    options: &[BasketballAim],
                }),
                Some(SettingsPage {
                    title: "Tetris",
                    help: Some(crate::shared::language::Text::StackHelp),
                    options: &[],
                }),
                Some(SettingsPage {
                    title: "Hockey",
                    help: Some(crate::shared::language::Text::HockeyHelp),
                    options: &[HockeyDifficulty],
                }),
            ] {
                let (width, height) = page.map_or((WIDTH, HEIGHT), |p| {
                    (settings_window::WIDTH, settings_window::height(p))
                });
                let mut surface =
                    Surface::new((width * scale) as i32, (height * scale) as i32).unwrap();
                let controls = if let Some(page) = page {
                    set_settings_page(page);
                    settings_content(surface.dc, scale);
                    settings_window::controls(page)
                } else {
                    content(surface.dc, scale);
                    vec![
                        (1, 20.0, 152.0, 140.0, 38.0),
                        (2, 170.0, 152.0, 130.0, 38.0),
                        (3, 274.0, 20.0, 26.0, 26.0),
                        (6, 240.0, 20.0, 26.0, 26.0),
                        (4, 24.0, 86.0, 28.0, 28.0),
                        (5, 268.0, 86.0, 28.0, 28.0),
                    ]
                };
                for (id, x, y, w, h) in controls {
                    let label = match id {
                        1 => language.text(Text::Play),
                        2 => language.text(Text::Hide),
                        11 => language.text(Text::Save),
                        12 => language.text(Text::Defaults),
                        13 => "Ctrl+Alt+Z",
                        17 => choice.label(language),
                        14 | 15 => page.unwrap().options[(id - 14) as usize]
                            .value(Settings::default(), language),
                        _ => "",
                    };
                    let r = rect(scale, x, y, w, h);
                    let layer = Surface::new(r.right - r.left, r.bottom - r.top).unwrap();
                    button(
                        layer.dc,
                        id as u32,
                        RECT {
                            left: 0,
                            top: 0,
                            right: r.right - r.left,
                            bottom: r.bottom - r.top,
                        },
                        scale,
                        label,
                        0,
                    );
                    unsafe {
                        BitBlt(
                            surface.dc,
                            r.left,
                            r.top,
                            r.right - r.left,
                            r.bottom - r.top,
                            Some(layer.dc),
                            0,
                            0,
                            SRCCOPY,
                        )
                        .unwrap();
                    }
                }
                surface
                    .save_bmp(&format!(
                        "target/ui-{}-{}-{}.bmp",
                        choice.key(),
                        (scale * 100.0) as u32,
                        page.map_or("panel", |p| p.title)
                    ))
                    .unwrap();
            }
        }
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
                super::renderer::font_face(),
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

#[cfg(test)]
pub(super) fn test_begin_animation(hwnd: HWND, index: usize, direction: i32) {
    CAROUSEL.with_borrow_mut(|s| {
        s.from = s.current;
        s.current = index;
        s.direction = direction;
        s.old_card = s.card.take();
        s.started = Some(Instant::now());
        s.queued = None;
    });
    unsafe {
        SetTimer(Some(hwnd), ANIMATION_TIMER, 16, None);
    }
}
#[cfg(test)]
pub(super) fn test_elapsed(milliseconds: u64) {
    CAROUSEL.with_borrow_mut(|s| {
        s.started = Some(Instant::now() - std::time::Duration::from_millis(milliseconds))
    });
}
#[cfg(test)]
pub(super) fn test_animating() -> bool {
    CAROUSEL.with_borrow(|s| s.started.is_some())
}

#[cfg(test)]
mod animation_tests {
    use super::*;
    #[test]
    fn export_animation_frames() {
        locale::apply(crate::shared::language::LanguageChoice::Chinese);
        for elapsed in [0, 60, 120, 240] {
            CAROUSEL.with_borrow_mut(|s| {
                s.current = 1;
                s.from = 0;
                s.direction = 1;
                s.invalidate();
                s.started = Some(Instant::now() - std::time::Duration::from_millis(elapsed));
            });
            let mut surface = Surface::new(480, 378).unwrap();
            content(surface.dc, 1.5);
            surface
                .save_bmp(&format!("target/carousel-{elapsed}.bmp"))
                .unwrap();
        }
    }
    #[test]
    fn single_pending_direction_and_finish() {
        let mut s = Carousel {
            started: Some(Instant::now()),
            ..Default::default()
        };
        assert!(s.queue(1));
        assert!(s.queue(1));
        assert!(s.queue(-1));
        assert_eq!(s.queued, Some(-1));
        assert_eq!(s.finish(), Some(-1));
        assert!(!s.queue(1));
        assert_eq!(s.progress(Instant::now()), 1.0);
        s.started = Some(Instant::now() - std::time::Duration::from_millis(300));
        assert_eq!(s.progress(Instant::now()), 1.0);
    }
}
