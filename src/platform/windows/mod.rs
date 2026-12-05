mod desktop;
mod panel;
mod renderer;
#[cfg(test)]
mod tests;

use crate::shared::{Dot, Icon, Point, Primitive};
use renderer::Surface;
use std::{cell::RefCell, collections::VecDeque, sync::mpsc};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentProcessId},
        UI::{
            Accessibility::*, Controls::DRAWITEMSTRUCT, HiDpi::*, Input::KeyboardAndMouse::*,
            Shell::SetWindowSubclass, WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};

const ICONS_READY: u32 = WM_APP + 1;
const FOREGROUND_CHANGED: u32 = WM_APP + 2;
const HOTKEY: i32 = 1;

pub enum Event {
    Play,
    Restart,
    Toggle,
    Hide,
    Down(Point),
    Move(Point),
    Up(Point),
    Cancel,
    Tick,
    Foreground,
    Environment,
    StartExpired,
    Icons(Vec<Icon>),
    Quit,
}
enum NativeEvent {
    Command(u16),
    Restart,
    Toggle,
    Hide,
    Mouse(u32, POINT),
    Cancel,
    Tick,
    Foreground,
    Environment,
    StartExpired,
    Icons,
    Quit,
}

thread_local! {
    // Callbacks only enqueue data; no application borrow crosses a reentrant Win32 call.
    static EVENTS: RefCell<VecDeque<NativeEvent>> = const { RefCell::new(VecDeque::new()) };
    static CONTROL: std::cell::Cell<HWND> = const { std::cell::Cell::new(HWND(std::ptr::null_mut())) };
}
fn enqueue(event: NativeEvent) {
    EVENTS.with_borrow_mut(|q| q.push_back(event));
}

// SAFETY: Windows invokes this on the creating thread. No application pointers cross FFI.
unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let is_control = CONTROL.with(|c| c.get()) == hwnd;
    match message {
        WM_PAINT if is_control => {
            panel::paint(hwnd);
            return LRESULT(0);
        }
        WM_ERASEBKGND if is_control => return LRESULT(1),
        WM_DRAWITEM if is_control => {
            // SAFETY: Windows supplies a valid DRAWITEMSTRUCT for this synchronous message.
            unsafe {
                panel::draw_button(&*(lp.0 as *const DRAWITEMSTRUCT));
            }
            return LRESULT(1);
        }
        WM_CTLCOLORSTATIC if is_control => return panel::style_status(HDC(wp.0 as *mut _)),
        WM_NCHITTEST if is_control => {
            let mut point = POINT {
                x: lp.0 as u16 as i16 as i32,
                y: (lp.0 >> 16) as u16 as i16 as i32,
            };
            unsafe {
                let _ = ScreenToClient(hwnd, &mut point);
            }
            let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0;
            return LRESULT(
                if point.y < (70.0 * scale) as i32 && point.x < (310.0 * scale) as i32 {
                    HTCAPTION
                } else {
                    HTCLIENT
                } as isize,
            );
        }
        WM_COMMAND => enqueue(NativeEvent::Command((wp.0 & 0xffff) as u16)),
        WM_HOTKEY => enqueue(NativeEvent::Toggle),
        WM_LBUTTONDOWN | WM_MOUSEMOVE | WM_LBUTTONUP => {
            let mut point = POINT {
                x: lp.0 as u16 as i16 as i32,
                y: (lp.0 >> 16) as u16 as i16 as i32,
            };
            // SAFETY: mouse coordinates belong to this live callback HWND.
            unsafe {
                let _ = ClientToScreen(hwnd, &mut point);
            }
            enqueue(NativeEvent::Mouse(message, point));
        }
        WM_RBUTTONDOWN | WM_CAPTURECHANGED | WM_CANCELMODE => enqueue(NativeEvent::Cancel),
        WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => enqueue(NativeEvent::Hide),
        WM_KEYDOWN if wp.0 == b'R' as usize => enqueue(NativeEvent::Restart),
        WM_TIMER if wp.0 == 2 => {
            unsafe {
                let _ = KillTimer(Some(hwnd), 2);
            }
            enqueue(NativeEvent::StartExpired);
        }
        WM_TIMER => enqueue(NativeEvent::Tick),
        FOREGROUND_CHANGED => enqueue(NativeEvent::Foreground),
        ICONS_READY => enqueue(NativeEvent::Icons),
        WM_DISPLAYCHANGE | WM_DPICHANGED | WM_POWERBROADCAST => enqueue(NativeEvent::Environment),
        WM_CLOSE => enqueue(if CONTROL.with(|c| c.get()) == hwnd {
            NativeEvent::Quit
        } else {
            NativeEvent::Hide
        }),
        _ => return unsafe { DefWindowProcW(hwnd, message, wp, lp) },
    }
    LRESULT(0)
}

unsafe extern "system" fn foreground_event(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    // Out-of-context WinEvents are delivered on our UI thread.
    CONTROL.with(|c| unsafe {
        let _ = PostMessageW(Some(c.get()), FOREGROUND_CHANGED, WPARAM(0), LPARAM(0));
    });
}

struct Window(HWND);
impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: each HWND is uniquely owned and destroyed on its creating thread.
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}
struct Hook(HWINEVENTHOOK);
impl Drop for Hook {
    fn drop(&mut self) {
        unsafe {
            let _ = UnhookWinEvent(self.0);
        }
    }
}
struct Hotkey(HWND);
impl Drop for Hotkey {
    fn drop(&mut self) {
        unsafe {
            let _ = UnregisterHotKey(Some(self.0), HOTKEY);
        }
    }
}

struct Area {
    rect: RECT,
    scale: f32,
}
impl Area {
    fn read(monitor: HMONITOR) -> Result<Self> {
        // SAFETY: correctly sized output structure and a system-provided monitor handle.
        unsafe {
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            GetMonitorInfoW(monitor, &mut info).ok()?;
            let (mut x, mut y) = (96, 96);
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y)?;
            let scale = x as f32 / 96.0;
            let margin = (16.0 * scale) as i32;
            let mut rect = info.rcWork;
            rect.left += margin;
            rect.top += margin;
            rect.right -= margin;
            rect.bottom -= margin;
            Ok(Self { rect, scale })
        }
    }
}

/// Safe native capabilities. This module knows no individual games or game rules.
pub struct Platform {
    // Registrations and receiver drop before the windows they refer to.
    _hook: Hook,
    _hotkey: Option<Hotkey>,
    icons: mpsc::Receiver<Vec<Icon>>,
    icon_requests: mpsc::Sender<()>,
    icon_loading: bool,
    control: Window,
    actor: Window,
    preview: Window,
    scenery: Window,
    status: HWND,
    _status_font: panel::Font,
    area: Area,
    actor_surface: Surface,
    preview_surface: Option<Surface>,
    scenery_surface: Option<Surface>,
    timer: bool,
    actor_uploaded: bool,
}

impl Drop for Platform {
    fn drop(&mut self) {
        self.hide();
    }
}

fn create_window(
    title: PCWSTR,
    style: WINDOW_STYLE,
    ex: WINDOW_EX_STYLE,
    rect: RECT,
) -> Result<Window> {
    // SAFETY: the registered class and static UTF-16 strings are valid for window creation.
    unsafe {
        Ok(Window(CreateWindowExW(
            ex,
            w!("DeskPlayWindow"),
            title,
            style,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            None,
            None,
            Some(GetModuleHandleW(None)?.into()),
            None,
        )?))
    }
}

pub fn show_error(message: &str) {
    let text: Vec<_> = message.encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            w!("DeskPlay"),
            MB_OK | MB_ICONERROR,
        );
    }
}

impl Platform {
    pub fn new() -> Result<Self> {
        Self::create(true)
    }

    fn create(show_panel: bool) -> Result<Self> {
        // SAFETY: native state stays on this thread. The worker owns its COM apartment.
        unsafe {
            // No editable text exists in this prototype. Opt this process out of IME loading;
            // this changes neither the user's input method nor any other application's state.
            let _ = windows::Win32::UI::Input::Ime::ImmDisableIME(u32::MAX);
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)?;
            let instance = GetModuleHandleW(None)?;
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance.into(),
                lpszClassName: w!("DeskPlayWindow"),
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return Err(windows::core::Error::from_thread());
            }
            let mut cursor = POINT::default();
            GetCursorPos(&mut cursor)?;
            let area = Area::read(MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST))?;
            let s = area.scale;
            let control = create_window(
                w!("DeskPlay"),
                WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN,
                WINDOW_EX_STYLE(0),
                RECT {
                    left: area.rect.left + 40,
                    top: area.rect.top + 40,
                    right: area.rect.left + 40 + (panel::WIDTH * s) as i32,
                    bottom: area.rect.top + 40 + (panel::HEIGHT * s) as i32,
                },
            )?;
            CONTROL.with(|c| c.set(control.0));
            panel::round_window(control.0, s)?;
            for (id, title, bounds) in [
                (1usize, w!("Play"), panel::rect(s, 28.0, 164.0, 212.0, 44.0)),
                (2, w!("Hide"), panel::rect(s, 252.0, 164.0, 100.0, 44.0)),
                (3, w!("Exit"), panel::rect(s, 322.0, 24.0, 30.0, 30.0)),
            ] {
                let button = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("BUTTON"),
                    title,
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
                    bounds.left,
                    bounds.top,
                    bounds.right - bounds.left,
                    bounds.bottom - bounds.top,
                    Some(control.0),
                    Some(HMENU(id as *mut _)),
                    Some(instance.into()),
                    None,
                )?;
                SetWindowSubclass(button, Some(panel::button_proc), 1, 0).ok()?;
            }
            let status = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("Ready"),
                WS_CHILD | WS_VISIBLE,
                (28.0 * s) as i32,
                (227.0 * s) as i32,
                (210.0 * s) as i32,
                (20.0 * s) as i32,
                Some(control.0),
                None,
                Some(instance.into()),
                None,
            )?;
            let status_font = panel::Font::status(s)?;
            SendMessageW(
                status,
                WM_SETFONT,
                Some(WPARAM(status_font.0.0 as usize)),
                Some(LPARAM(1)),
            );
            let small = RECT {
                left: area.rect.left,
                top: area.rect.top,
                right: area.rect.left + 48,
                bottom: area.rect.top + 48,
            };
            // Unowned tool windows remain usable while the control window is minimized.
            let actor = create_window(
                w!("DeskPlay Ball"),
                WS_POPUP,
                WS_EX_LAYERED | WS_EX_TOOLWINDOW,
                small,
            )?;
            let preview = create_window(
                w!("DeskPlay Trajectory"),
                WS_POPUP,
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
                small,
            )?;
            let scenery = create_window(
                w!("DeskPlay Scenery"),
                WS_POPUP,
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
                small,
            )?;
            let hotkey = if !show_panel {
                None
            } else if RegisterHotKey(
                Some(control.0),
                HOTKEY,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                b'H' as u32,
            )
            .is_ok()
            {
                Some(Hotkey(control.0))
            } else {
                MessageBoxW(
                    Some(control.0),
                    w!("Ctrl+Alt+H is in use. You can still use Play and Hide."),
                    w!("Shortcut in use"),
                    MB_OK | MB_ICONWARNING,
                );
                None
            };
            let hook = Hook(SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(foreground_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            ));
            if hook.0.is_invalid() {
                return Err(windows::core::Error::from_thread());
            }
            let (tx, rx) = mpsc::channel();
            let notify = control.0.0 as usize;
            let mut actor_surface =
                Surface::new((48.0 * s).round() as i32, (48.0 * s).round() as i32)?;
            actor_surface.actor(None);
            let (icon_requests, requests) = mpsc::channel();
            std::thread::spawn(move || {
                for () in requests {
                    let icons = match desktop::load_icons() {
                        Ok(loaded) => {
                            eprintln!("DeskPlay icons: {}", loaded.summary);
                            loaded.icons
                        }
                        Err(error) => {
                            eprintln!("DeskPlay Shell: {error}");
                            Vec::new()
                        }
                    };
                    if tx.send(icons).is_err() {
                        break;
                    }
                    let _ = PostMessageW(
                        Some(HWND(notify as *mut _)),
                        ICONS_READY,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            });
            let _ = icon_requests.send(());
            let platform = Self {
                _hook: hook,
                _hotkey: hotkey,
                icons: rx,
                icon_requests,
                icon_loading: true,
                control,
                actor,
                preview,
                scenery,
                status,
                _status_font: status_font,
                area,
                actor_surface,
                preview_surface: None,
                scenery_surface: None,
                timer: false,
                actor_uploaded: false,
            };
            if show_panel {
                let _ = ShowWindow(platform.control.0, SW_SHOW);
            }
            Ok(platform)
        }
    }

    pub fn dimensions(&self) -> (f32, f32) {
        (
            (self.area.rect.right - self.area.rect.left) as f32 / self.area.scale,
            (self.area.rect.bottom - self.area.rect.top) as f32 / self.area.scale,
        )
    }

    pub fn status(&self, value: &str) {
        let wide: Vec<_> = value.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let _ = SetWindowTextW(self.status, PCWSTR(wide.as_ptr()));
        }
    }

    /// Only explicit Play requests may minimize other applications. Shell transitions are
    /// asynchronous: foreground events complete the start; one timeout prevents a stale request.
    pub fn show_desktop(&self) -> Result<()> {
        desktop::show_desktop()?;
        unsafe {
            let _ = ShowWindow(self.control.0, SW_MINIMIZE);
            // The Play click explicitly authorizes focusing the desktop for this session.
            let _ = SetForegroundWindow(GetShellWindow());
            if SetTimer(Some(self.control.0), 2, 2000, None) == 0 {
                return Err(windows::core::Error::from_thread());
            }
        }
        Ok(())
    }

    pub fn finish_start(&self, failed: bool) {
        unsafe {
            let _ = KillTimer(Some(self.control.0), 2);
            if failed {
                let _ = ShowWindow(self.control.0, SW_SHOWNOACTIVATE);
            }
        }
        if failed {
            self.status("Try Play again");
        }
    }

    /// Refresh geometry without activating an overlay or displacing another application.
    pub fn prepare_game(&mut self) -> Result<bool> {
        if !self.desktop_available() {
            self.status("Show desktop to play");
            return Ok(false);
        }
        unsafe {
            if GetForegroundWindow() == self.control.0 {
                let _ = ShowWindow(self.control.0, SW_MINIMIZE);
            }
        }
        if !self.desktop_available() {
            unsafe {
                let _ = ShowWindow(self.control.0, SW_SHOWNOACTIVATE);
            }
            self.status("Show desktop to play");
            return Ok(false);
        }
        let monitor = unsafe {
            MonitorFromPoint(
                POINT {
                    x: self.area.rect.left,
                    y: self.area.rect.top,
                },
                MONITOR_DEFAULTTONEAREST,
            )
        };
        self.area = Area::read(monitor)?;
        let size = (48.0 * self.area.scale).round() as i32;
        self.actor_surface = Surface::new(size, size)?;
        self.actor_uploaded = false;
        Ok(true)
    }

    pub fn desktop_available(&self) -> bool {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_invalid() {
                return false;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == GetCurrentProcessId() {
                return true;
            }
            self.desktop_is_foreground()
        }
    }

    pub fn desktop_is_foreground(&self) -> bool {
        unsafe {
            let hwnd = GetForegroundWindow();
            let mut name = [0u16; 128];
            let len = GetClassNameW(hwnd, &mut name);
            matches!(
                String::from_utf16_lossy(&name[..len as usize]).as_str(),
                "Progman" | "WorkerW"
            )
        }
    }

    pub fn set_icon(&mut self, icon: Option<&Icon>) {
        self.actor_surface.actor(icon);
        self.actor_uploaded = false;
    }
    pub fn capture(&self) {
        unsafe {
            SetCapture(self.actor.0);
            let _ = SetFocus(Some(self.actor.0));
        }
    }
    pub fn release_capture(&self) {
        unsafe {
            if GetCapture() == self.actor.0 {
                let _ = ReleaseCapture();
            }
        }
    }
    pub fn animate(&mut self, enabled: bool) -> Result<()> {
        if enabled == self.timer {
            return Ok(());
        }
        unsafe {
            if enabled {
                if SetTimer(Some(self.control.0), 1, 16, None) == 0 {
                    return Err(windows::core::Error::from_thread());
                }
            } else {
                let _ = KillTimer(Some(self.control.0), 1);
            }
        }
        self.timer = enabled;
        Ok(())
    }
    pub fn hide(&mut self) {
        self.finish_start(false);
        let _ = self.animate(false);
        self.release_capture();
        unsafe {
            let _ = ShowWindow(self.actor.0, SW_HIDE);
            let _ = ShowWindow(self.scenery.0, SW_HIDE);
            if IsWindowVisible(self.preview.0).as_bool() {
                let _ = ShowWindow(self.preview.0, SW_HIDE);
            }
        }
        self.preview_surface = None;
        self.scenery_surface = None;
    }
}

impl Platform {
    pub fn draw(&mut self, position: Point, radius: f32, dots: &[Dot]) -> Result<()> {
        let scale = self.area.scale;
        let x = self.area.rect.left + ((position.x - radius) * scale).round() as i32;
        let y = self.area.rect.top + ((position.y - radius) * scale).round() as i32;
        // Keep the sprite's hit region during flight; repeated clicks must not launch real items.
        if self.actor_uploaded {
            // Only move the existing compositor bitmap during flight, without uploading it again.
            unsafe {
                SetWindowPos(
                    self.actor.0,
                    None,
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                )?;
            }
        } else {
            self.actor_surface.present(self.actor.0, x, y)?;
            self.actor_uploaded = true;
        }
        unsafe {
            if !IsWindowVisible(self.actor.0).as_bool() {
                let _ = ShowWindow(self.actor.0, SW_SHOWNOACTIVATE);
            }
        }
        if dots.is_empty() {
            unsafe {
                if IsWindowVisible(self.preview.0).as_bool() {
                    let _ = ShowWindow(self.preview.0, SW_HIDE);
                }
            }
        } else {
            let left = dots
                .iter()
                .map(|d| ((d.center.x - d.radius) * scale).floor() as i32)
                .min()
                .unwrap()
                .max(0);
            let top = dots
                .iter()
                .map(|d| ((d.center.y - d.radius) * scale).floor() as i32)
                .min()
                .unwrap()
                .max(0);
            let right = dots
                .iter()
                .map(|d| ((d.center.x + d.radius) * scale).ceil() as i32)
                .max()
                .unwrap()
                .min(self.area.rect.right - self.area.rect.left);
            let bottom = dots
                .iter()
                .map(|d| ((d.center.y + d.radius) * scale).ceil() as i32)
                .max()
                .unwrap()
                .min(self.area.rect.bottom - self.area.rect.top);
            if right > left && bottom > top {
                let mut surface = Surface::new(right - left, bottom - top)?;
                surface.dots(dots, scale, left, top);
                surface.present(
                    self.preview.0,
                    self.area.rect.left + left,
                    self.area.rect.top + top,
                )?;
                self.preview_surface = Some(surface);
                unsafe {
                    if !IsWindowVisible(self.preview.0).as_bool() {
                        let _ = ShowWindow(self.preview.0, SW_SHOWNOACTIVATE);
                    }
                }
            }
        }
        Ok(())
    }

    pub fn next_event(&mut self) -> Result<Event> {
        loop {
            if let Some(event) = self.pending_event() {
                return Ok(event);
            }
            let mut message = MSG::default();
            unsafe {
                match GetMessageW(&mut message, None, 0, 0).0 {
                    -1 => return Err(windows::core::Error::from_thread()),
                    0 => return Ok(Event::Quit),
                    _ => {}
                }
                if (message.hwnd == self.control.0
                    || IsChild(self.control.0, message.hwnd).as_bool())
                    && IsDialogMessageW(self.control.0, &message).as_bool()
                {
                    continue;
                }
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }

    fn pending_event(&mut self) -> Option<Event> {
        while let Some(event) = EVENTS.with_borrow_mut(|q| q.pop_front()) {
            return Some(match event {
                NativeEvent::Command(1) => Event::Play,
                NativeEvent::Command(2) | NativeEvent::Hide => Event::Hide,
                NativeEvent::Command(3) | NativeEvent::Quit => Event::Quit,
                NativeEvent::Command(_) => continue,
                NativeEvent::Toggle => Event::Toggle,
                NativeEvent::Restart => Event::Restart,
                NativeEvent::Cancel => Event::Cancel,
                NativeEvent::Tick => Event::Tick,
                NativeEvent::Foreground => Event::Foreground,
                NativeEvent::Environment => Event::Environment,
                NativeEvent::StartExpired => Event::StartExpired,
                NativeEvent::Icons => match self.icons.try_recv() {
                    Ok(icons) => {
                        self.icon_loading = false;
                        Event::Icons(icons)
                    }
                    Err(_) => continue,
                },
                NativeEvent::Mouse(message, p) => {
                    let point = Point::new(
                        (p.x - self.area.rect.left) as f32 / self.area.scale,
                        (p.y - self.area.rect.top) as f32 / self.area.scale,
                    );
                    match message {
                        WM_LBUTTONDOWN => Event::Down(point),
                        WM_LBUTTONUP => Event::Up(point),
                        _ => Event::Move(point),
                    }
                }
            });
        }
        None
    }
}

impl Platform {
    pub fn refresh_icons(&mut self) {
        if !self.icon_loading && self.icon_requests.send(()).is_ok() {
            self.icon_loading = true;
        }
    }
    pub fn set_scene(&mut self, primitives: &[Primitive]) -> Result<()> {
        let mut min = Point::new(f32::MAX, f32::MAX);
        let mut max = Point::new(0.0, 0.0);
        for primitive in primitives {
            let (a, b) = match primitive {
                Primitive::Line {
                    from, to, width, ..
                } => (
                    Point::new(from.x.min(to.x) - width, from.y.min(to.y) - width),
                    Point::new(from.x.max(to.x) + width, from.y.max(to.y) + width),
                ),
                Primitive::Circle(dot) => (
                    Point::new(dot.center.x - dot.radius, dot.center.y - dot.radius),
                    Point::new(dot.center.x + dot.radius, dot.center.y + dot.radius),
                ),
                Primitive::Text { at, text, size } => (
                    *at,
                    Point::new(at.x + text.len() as f32 * size, at.y + size * 1.5),
                ),
            };
            min.x = min.x.min(a.x);
            min.y = min.y.min(a.y);
            max.x = max.x.max(b.x);
            max.y = max.y.max(b.y);
        }
        if primitives.is_empty() {
            return Ok(());
        }
        let scale = self.area.scale;
        let left = (min.x * scale).floor() as i32 - 2;
        let top = (min.y * scale).floor() as i32 - 2;
        let mut surface = Surface::new(
            (max.x * scale).ceil() as i32 - left + 2,
            (max.y * scale).ceil() as i32 - top + 2,
        )?;
        surface.scene(primitives, scale, Point::new(left as f32, top as f32));
        surface.present(
            self.scenery.0,
            self.area.rect.left + left,
            self.area.rect.top + top,
        )?;
        self.scenery_surface = Some(surface);
        unsafe {
            if !IsWindowVisible(self.scenery.0).as_bool() {
                let _ = ShowWindow(self.scenery.0, SW_SHOWNOACTIVATE);
            }
            // Keep the moving sprite above scenery, without making either window topmost.
            SetWindowPos(
                self.scenery.0,
                Some(self.actor.0),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
pub fn export_scene_preview(primitives: &[Primitive]) {
    let mut surface = Surface::new(1280, 720).unwrap();
    surface.scene(primitives, 1.0, Point::default());
    surface.save_bmp("target/game-preview.bmp").unwrap();
}
