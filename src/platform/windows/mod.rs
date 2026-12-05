use crate::shared::language::{Language, Text};
mod desktop;
mod desktop_state;
pub use desktop_state::DesktopVisibility;
mod files;
pub use files::{data_file, write_file};
mod instance;
pub use instance::{Instance, notify_existing};
mod input;
mod locale;
mod moving_sprites;
mod panel;
mod pause_menu;
mod renderer;
mod settings_window;
mod startup;
#[cfg(test)]
mod tests;
mod tray;

use crate::shared::settings::{Settings, SettingsPage, Shortcut};
use crate::shared::{Dot, GameKey, Icon, Point, Primitive};
use renderer::Surface;
use settings_window::SettingsWindow;
use std::{cell::RefCell, collections::VecDeque, sync::mpsc};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{
            LibraryLoader::{GetModuleHandleW, GetProcAddress},
            RemoteDesktop::*,
            Threading::GetCurrentProcessId,
        },
        UI::{
            Accessibility::*, Controls::DRAWITEMSTRUCT, HiDpi::*, Input::KeyboardAndMouse::*,
            Shell::SetWindowSubclass, WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};

const ICONS_READY: u32 = WM_APP + 1;
// MAKEINTRESOURCEW encoding of the icon ID in assets/deskplay.rc; never dereferenced.
const APP_ICON: PCWSTR = PCWSTR(101usize as *const u16);
const FOREGROUND_CHANGED: u32 = WM_APP + 2;
const HOTKEY: i32 = 1;
const EXIT_HOTKEY: i32 = 3;
const RESTART_HOTKEY: i32 = 4;
const RESTART_SHORTCUT: Shortcut = Shortcut {
    modifiers: 3,
    key: b'R' as u32,
};
const EXIT_SHORTCUT: Shortcut = Shortcut {
    modifiers: 3,
    key: b'Q' as u32,
};
const EVENTS_READY: u32 = WM_APP + 3;

pub enum Event {
    ExternalFocus,
    AimInput { position: Option<Point>, wheel: i32 },
    PauseToggle,
    Resume,
    GameSettings,
    LanguageChanged,
    Play,
    Restart,
    Toggle,
    Hide,
    Down(Point),
    DoubleDown(Point),
    Move(Point),
    Up(Point),
    Key(GameKey, bool),
    GameFocus(bool),
    Cancel,
    Tick,
    Foreground,
    Environment,
    DesktopChanged,
    StartPoll,
    Icons(Vec<Icon>),
    Quit,
    Suspend(bool),
    SaveSettings(Settings),
    SelectGame(i32),
}
enum NativeEvent {
    PanelTick,
    LanguageChanged,
    Command(u16),
    Restart,
    Toggle,
    Hide,
    Mouse(u32, POINT),
    RawMouse(input::MouseSample, POINT),
    Key(GameKey, bool),
    GameFocus(bool),
    Cancel,
    Tick,
    Foreground,
    Environment,
    StartPoll,
    Icons,
    ClosePanel,
    CloseSettings,
    OpenPanel,
    TrayMenu,
    RecreateTray,
    Shortcut(Shortcut),
    CancelShortcut,
    Suspend(bool),
}

thread_local! {
    static EXTERNAL_FOCUS:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};
    static AIM_MOUSE_ENABLED:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};
    static PAUSE_WINDOW:std::cell::Cell<HWND>=const {std::cell::Cell::new(HWND(std::ptr::null_mut()))};
    static STATUS_TEXT:std::cell::Cell<Text>=const {std::cell::Cell::new(Text::Ready)};
    static GAME_KEYS: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
    // Callbacks only enqueue data; no application borrow crosses a reentrant Win32 call.
    static EVENTS: RefCell<VecDeque<NativeEvent>> = const { RefCell::new(VecDeque::new()) };
    static SETTINGS: std::cell::Cell<HWND> = const { std::cell::Cell::new(HWND(std::ptr::null_mut())) };
    static TRAY_MENU_PENDING: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
    static QUIT_REQUESTED: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
    static CAPTURING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TASKBAR_MESSAGE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static LAYER_QUEUED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static LAYERS: std::cell::Cell<[HWND;3]> = const {std::cell::Cell::new([HWND(std::ptr::null_mut());3])};
    static CONTROL: std::cell::Cell<HWND> = const { std::cell::Cell::new(HWND(std::ptr::null_mut())) };
}
fn enqueue(event: NativeEvent) {
    let wake = EVENTS.with_borrow_mut(|q| {
        let empty = q.is_empty();
        q.push_back(event);
        empty
    });
    if wake {
        CONTROL.with(|c| unsafe {
            if !c.get().is_invalid() {
                let _ = PostMessageW(Some(c.get()), EVENTS_READY, WPARAM(0), LPARAM(0));
            }
        });
    }
}
fn request_tray_menu() {
    if !TRAY_MENU_PENDING.with(|v| v.replace(true)) {
        enqueue(NativeEvent::TrayMenu);
    }
}
fn request_quit() {
    QUIT_REQUESTED.with(|v| v.set(true));
    // End the native popup loop, so the global exit shortcut works while a menu is open.
    unsafe {
        let _ = EndMenu();
    }
    enqueue(NativeEvent::Command(104));
}

// SAFETY: Windows invokes this on the creating thread. No application pointers cross FFI.
unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let is_control = CONTROL.with(|c| c.get()) == hwnd;
    let is_settings = SETTINGS.with(|c| c.get()) == hwnd;
    let is_pause = PAUSE_WINDOW.with(|h| h.get()) == hwnd;
    let is_layer = LAYERS.with(|v| v.get().contains(&hwnd));
    if message != 0 && message == TASKBAR_MESSAGE.with(|c| c.get()) {
        enqueue(NativeEvent::RecreateTray);
        return LRESULT(0);
    }
    match message {
        EVENTS_READY => return LRESULT(0),
        WM_SHOWWINDOW if is_control && wp.0 == 0 => {
            panel::settle(hwnd);
            return unsafe { DefWindowProcW(hwnd, message, wp, lp) };
        }
        WM_SIZE if is_control && wp.0 == SIZE_MINIMIZED as usize => {
            panel::settle(hwnd);
            return unsafe { DefWindowProcW(hwnd, message, wp, lp) };
        }
        WM_SHOWWINDOW if is_layer && wp.0 == 0 => {
            queue_layers();
            return unsafe { DefWindowProcW(hwnd, message, wp, lp) };
        }
        WM_SIZE if is_layer && wp.0 == SIZE_MINIMIZED as usize => {
            queue_layers();
            return unsafe { DefWindowProcW(hwnd, message, wp, lp) };
        }
        WM_WINDOWPOSCHANGED if is_layer => {
            // SAFETY: Windows supplies WINDOWPOS for the duration of this callback.
            if unsafe { (*(lp.0 as *const WINDOWPOS)).flags.contains(SWP_HIDEWINDOW) } {
                queue_layers();
            }
            return unsafe { DefWindowProcW(hwnd, message, wp, lp) };
        }
        WM_PAINT if is_pause => {
            pause_menu::PauseMenu::paint(hwnd);
            return LRESULT(0);
        }
        WM_PAINT if is_settings => {
            panel::paint_settings(hwnd);
            return LRESULT(0);
        }
        WM_PAINT if is_control => {
            panel::paint(hwnd);
            return LRESULT(0);
        }
        WM_ERASEBKGND if is_control || is_settings || is_pause => return LRESULT(1),
        WM_DRAWITEM if is_control || is_settings || is_pause => {
            // SAFETY: Windows supplies a valid DRAWITEMSTRUCT for this synchronous message.
            unsafe {
                panel::draw_button(&*(lp.0 as *const DRAWITEMSTRUCT));
            }
            return LRESULT(1);
        }
        WM_CTLCOLORSTATIC if is_control || is_settings => {
            return panel::style_status(HDC(wp.0 as *mut _));
        }
        WM_NCHITTEST if is_control || is_settings => {
            let mut point = POINT {
                x: lp.0 as u16 as i16 as i32,
                y: (lp.0 >> 16) as u16 as i16 as i32,
            };
            unsafe {
                let _ = ScreenToClient(hwnd, &mut point);
            }
            let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0;
            return LRESULT(
                if point.y < (62.0 * scale) as i32 && point.x < (232.0 * scale) as i32 {
                    HTCAPTION
                } else {
                    HTCLIENT
                } as isize,
            );
        }
        tray::MESSAGE => match (lp.0 as u32) & 0xffff {
            windows::Win32::UI::Shell::NIN_SELECT | 1025 => enqueue(NativeEvent::OpenPanel),
            WM_CONTEXTMENU => request_tray_menu(),
            _ => {}
        },
        WM_COMMAND => {
            let id = (wp.0 & 0xffff) as u16;
            if is_control && id == 104 {
                request_quit();
                return LRESULT(0);
            }
            enqueue(NativeEvent::Command(if is_settings && id == 1 {
                11
            } else if is_settings && id == 2 {
                16
            } else {
                id
            }));
        }
        WM_HOTKEY if wp.0 == EXIT_HOTKEY as usize => request_quit(),
        WM_HOTKEY if wp.0 == RESTART_HOTKEY as usize => {
            // End the popup loop on this UI thread before processing Restart.
            unsafe {
                let _ = EndMenu();
            }
            enqueue(NativeEvent::Restart);
        }
        WM_HOTKEY if wp.0 == 1 || wp.0 == 2 => enqueue(NativeEvent::Toggle),
        WM_INPUT => {
            if AIM_MOUSE_ENABLED.with(|v| v.get())
                && let Some(sample) = input::read(lp)
            {
                let mut point = POINT::default();
                if unsafe { GetCursorPos(&mut point) }.is_ok() {
                    enqueue(NativeEvent::RawMouse(sample, point));
                }
            }
            // DefWindowProc releases the foreground raw-input packet's native resources.
            return unsafe { DefWindowProcW(hwnd, message, wp, lp) };
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_MOUSEMOVE | WM_LBUTTONUP if is_layer => {
            if message == WM_MOUSEMOVE && AIM_MOUSE_ENABLED.with(|v| v.get()) {
                return LRESULT(0);
            }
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
        WM_SETFOCUS | WM_KILLFOCUS if LAYERS.with(|v| v.get()[0]) == hwnd => {
            if message == WM_KILLFOCUS {
                AIM_MOUSE_ENABLED.with(|v| v.set(false));
                EVENTS.with_borrow_mut(|q| {
                    q.retain(|e| {
                        !matches!(
                            e,
                            NativeEvent::Key(..)
                                | NativeEvent::RawMouse(..)
                                | NativeEvent::Mouse(..)
                        )
                    })
                });
            }
            enqueue(NativeEvent::GameFocus(message == WM_SETFOCUS))
        }
        WM_KEYDOWN | WM_KEYUP
            if is_layer && GAME_KEYS.with(|v| v.get()) && matches!(wp.0, 16 | 32 | 37..=40) =>
        {
            if message == WM_KEYDOWN && lp.0 & (1 << 30) != 0 {
                return LRESULT(0);
            }
            let key = match wp.0 {
                16 => GameKey::Shift,
                37 => GameKey::Left,
                38 => GameKey::Up,
                39 => GameKey::Right,
                40 => GameKey::Down,
                _ => GameKey::Space,
            };
            enqueue(NativeEvent::Key(key, message == WM_KEYDOWN));
            return LRESULT(0);
        }
        WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => enqueue(NativeEvent::Hide),
        WM_KEYDOWN if wp.0 == b'R' as usize => enqueue(NativeEvent::Restart),
        WM_TIMER if wp.0 == 2 => enqueue(NativeEvent::StartPoll),
        WM_TIMER if wp.0 == panel::ANIMATION_TIMER => enqueue(NativeEvent::PanelTick),
        WM_TIMER => enqueue(NativeEvent::Tick),
        FOREGROUND_CHANGED => {
            LAYER_QUEUED.with(|flag| flag.set(false));
            enqueue(NativeEvent::Foreground);
        }
        ICONS_READY => enqueue(NativeEvent::Icons),
        WM_DPICHANGED => {
            if is_control || is_settings {
                // SAFETY: WM_DPICHANGED supplies a RECT valid for this callback.
                unsafe {
                    let rect = &*(lp.0 as *const RECT);
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        rect.left,
                        rect.top,
                        rect.right - rect.left,
                        rect.bottom - rect.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
            enqueue(NativeEvent::Environment);
        }
        WM_DISPLAYCHANGE => enqueue(NativeEvent::Environment),
        WM_POWERBROADCAST if wp.0 as u32 == PBT_APMSUSPEND => enqueue(NativeEvent::Suspend(true)),
        WM_POWERBROADCAST if wp.0 as u32 == PBT_APMRESUMEAUTOMATIC => {
            enqueue(NativeEvent::Suspend(false))
        }
        WM_WTSSESSION_CHANGE if wp.0 == 7 => enqueue(NativeEvent::Suspend(true)),
        WM_WTSSESSION_CHANGE if wp.0 == 8 => enqueue(NativeEvent::Suspend(false)),
        WM_CLOSE => enqueue(if is_control {
            NativeEvent::ClosePanel
        } else if is_settings {
            NativeEvent::CloseSettings
        } else {
            NativeEvent::Hide
        }),
        _ => return unsafe { DefWindowProcW(hwnd, message, wp, lp) },
    }
    LRESULT(0)
}

fn is_desktop_window(hwnd: HWND) -> bool {
    // A Shell view child can be the foreground HWND. Validate its root and owner,
    // not just a class name (and never infer desktop focus from visible wallpaper).
    unsafe {
        let shell = GetShellWindow();
        if hwnd.is_invalid() || shell.is_invalid() {
            return false;
        }
        let mut shell_pid = 0;
        let mut pid = 0;
        GetWindowThreadProcessId(shell, Some(&mut shell_pid));
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid != shell_pid {
            return false;
        }
        let root = GetAncestor(hwnd, GA_ROOT);
        if root == shell {
            return true;
        }
        let mut name = [0u16; 128];
        let len = GetClassNameW(root, &mut name).max(0) as usize;
        String::from_utf16_lossy(&name[..len]) == "WorkerW"
            && FindWindowExW(Some(root), None, w!("SHELLDLL_DefView"), None).is_ok()
    }
}
fn external_window(hwnd: HWND) -> bool {
    if hwnd.is_invalid() {
        return false;
    }
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    pid != unsafe { GetCurrentProcessId() } && !is_desktop_window(hwnd)
}
unsafe extern "system" fn foreground_event(
    _: HWINEVENTHOOK,
    _: u32,
    hwnd: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if external_window(hwnd) {
        EXTERNAL_FOCUS.with(|v| v.set(true));
    }
    queue_layers();
}

fn queue_layers() {
    if !LAYER_QUEUED.with(|flag| flag.replace(true)) {
        CONTROL.with(|c| unsafe {
            let _ = PostMessageW(Some(c.get()), FOREGROUND_CHANGED, WPARAM(0), LPARAM(0));
        });
    }
}
unsafe extern "system" fn window_event(
    _: HWINEVENTHOOK,
    _: u32,
    hwnd: HWND,
    object: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    let mut process = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut process));
    }
    if process == unsafe { GetCurrentProcessId() } {
        return;
    }
    if object == OBJID_WINDOW.0
        && !hwnd.is_invalid()
        && unsafe { GetAncestor(hwnd, GA_ROOT) } == hwnd
    {
        queue_layers();
    }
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
struct Hotkey {
    hwnd: HWND,
    id: i32,
    shortcut: Shortcut,
}
impl Hotkey {
    fn register(hwnd: HWND, id: i32, shortcut: Shortcut) -> Result<Self> {
        unsafe {
            RegisterHotKey(
                Some(hwnd),
                id,
                HOT_KEY_MODIFIERS(shortcut.modifiers) | MOD_NOREPEAT,
                shortcut.key,
            )?;
        }
        Ok(Self { hwnd, id, shortcut })
    }
}
impl Drop for Hotkey {
    fn drop(&mut self) {
        unsafe {
            let _ = UnregisterHotKey(Some(self.hwnd), self.id);
        }
    }
}

struct Area {
    rect: RECT,
    scale: f32,
}
impl Area {
    fn read(monitor: HMONITOR, inset: f32) -> Result<Self> {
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
            let margin = (inset * scale) as i32;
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
    _window_hook: Hook,
    tray: Option<tray::Tray>,
    settings_window: Option<SettingsWindow>,
    pause_menu: Option<pause_menu::PauseMenu>,
    configuration: Settings,
    settings_page: SettingsPage,
    area_inset: f32,
    _hotkey: Option<Hotkey>,
    _exit_hotkey: Option<Hotkey>,
    _restart_hotkey: Option<Hotkey>,
    icons: mpsc::Receiver<(Vec<Icon>, Option<i32>)>,
    icon_requests: mpsc::Sender<()>,
    icon_loading: bool,
    icon_error: Option<i32>,
    icon_count: usize,
    start_timer: bool,
    control: Window,
    actor: Window,
    preview: Window,
    scenery: Window,
    status: HWND,
    _status_font: panel::Font,
    area: Area,
    actor_surface: Surface,
    objects_surface: Option<Surface>,
    moving_sprites: Option<moving_sprites::MovingSprites>,
    preview_surface: Option<Surface>,
    scenery_surface: Option<Surface>,
    timer: bool,
    actor_uploaded: bool,
    actor_clip: Option<RECT>,
    aim_mouse: RefCell<Option<input::ForegroundMouse>>,
    controls_enabled: bool,
    layer_positions: [Option<Point>; 3],
}

impl Drop for Platform {
    fn drop(&mut self) {
        self.hide();
        TRAY_MENU_PENDING.with(|v| v.set(false));
        QUIT_REQUESTED.with(|v| v.set(false));
        unsafe {
            let _ = WTSUnRegisterSessionNotification(self.control.0);
        }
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

fn set_text(hwnd: HWND, text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(wide.as_ptr()));
    }
}
fn make_button(parent: HWND, id: usize, label: PCWSTR, bounds: RECT) -> Result<HWND> {
    unsafe {
        let button = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("BUTTON"),
            label,
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
            bounds.left,
            bounds.top,
            bounds.right - bounds.left,
            bounds.bottom - bounds.top,
            Some(parent),
            Some(HMENU(id as *mut _)),
            Some(GetModuleHandleW(None)?.into()),
            None,
        )?;
        SetWindowSubclass(button, Some(panel::button_proc), 1, 0).ok()?;
        Ok(button)
    }
}

pub fn show_error(message: &str) {
    let message = locale::current().format(Text::StartupFailed, &[&message]);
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
    pub fn new(configuration: Settings) -> Result<Self> {
        Self::create_configured(true, configuration)
    }
    #[cfg(test)]
    pub(crate) fn create(show_panel: bool) -> Result<Self> {
        Self::create_configured(show_panel, Settings::default())
    }

    fn create_configured(show_panel: bool, configuration: Settings) -> Result<Self> {
        locale::apply(configuration.language);
        panel::invalidate();
        // SAFETY: native state stays on this thread. The worker owns its COM apartment.
        unsafe {
            // No editable text exists in this prototype. Opt this process out of IME loading;
            // this changes neither the user's input method nor any other application's state.
            let _ = windows::Win32::UI::Input::Ime::ImmDisableIME(u32::MAX);
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)?;
            let instance = GetModuleHandleW(None)?;
            let class = WNDCLASSW {
                style: CS_DBLCLKS,
                lpfnWndProc: Some(window_proc),
                hInstance: instance.into(),
                // LoadIconW returns a shared module resource; it must not be destroyed.
                hIcon: LoadIconW(Some(instance.into()), APP_ICON)?,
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
            let area = Area::read(MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST), 16.0)?;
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
            panel::set_shortcut(&configuration.shortcut.label());
            for (id, title, bounds) in [
                (1usize, w!("Play"), panel::rect(s, 20., 152., 140., 38.)),
                (2, w!("Hide"), panel::rect(s, 170., 152., 130., 38.)),
                (3, w!("Close"), panel::rect(s, 274., 20., 26., 26.)),
                (6, w!("Settings"), panel::rect(s, 240., 20., 26., 26.)),
                (4, w!("Previous game"), panel::rect(s, 24., 86., 28., 28.)),
                (5, w!("Next game"), panel::rect(s, 268., 86., 28., 28.)),
            ] {
                make_button(control.0, id, title, bounds)?;
            }
            let status = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("Ready"),
                WS_CHILD | WS_VISIBLE,
                (20.0 * s) as i32,
                (204.0 * s) as i32,
                (280.0 * s) as i32,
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
            LAYERS.with(|v| v.set([actor.0, preview.0, scenery.0]));
            let exit_hotkey = if show_panel {
                Hotkey::register(control.0, EXIT_HOTKEY, EXIT_SHORTCUT).ok()
            } else {
                None
            };
            let restart_hotkey = if show_panel {
                Hotkey::register(control.0, RESTART_HOTKEY, RESTART_SHORTCUT).ok()
            } else {
                None
            };
            let hotkey = if show_panel {
                Hotkey::register(control.0, HOTKEY, configuration.shortcut).ok()
            } else {
                None
            };
            if show_panel && hotkey.is_none() {
                STATUS_TEXT.with(|v| v.set(Text::ShortcutInUse));
                set_text(status, locale::current().text(Text::ShortcutInUse));
            }
            if show_panel && exit_hotkey.is_none() {
                STATUS_TEXT.with(|v| v.set(Text::ShortcutInUse));
                set_text(status, locale::current().text(Text::ShortcutInUse));
            }
            if show_panel && restart_hotkey.is_none() {
                STATUS_TEXT.with(|v| v.set(Text::ShortcutInUse));
                set_text(status, locale::current().text(Text::ShortcutInUse));
            }
            TASKBAR_MESSAGE.with(|slot| slot.set(RegisterWindowMessageW(w!("TaskbarCreated"))));
            let tray = if show_panel {
                tray::Tray::new(control.0).ok()
            } else {
                None
            };
            let _ = WTSRegisterSessionNotification(control.0, NOTIFY_FOR_THIS_SESSION);
            let window_hook = Hook(SetWinEventHook(
                EVENT_OBJECT_SHOW,
                EVENT_OBJECT_REORDER,
                None,
                Some(window_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            ));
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
                            (loaded.icons, None)
                        }
                        Err(error) => {
                            eprintln!("DeskPlay Shell HRESULT: {:?}", error.code());
                            (Vec::new(), Some(error.code().0))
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
            let mut platform = Self {
                _hook: hook,
                _window_hook: window_hook,
                tray,
                settings_window: None,
                pause_menu: None,
                configuration,
                settings_page: SettingsPage {
                    title: "Settings",
                    help: None,
                    options: &[],
                },
                area_inset: 16.0,
                _hotkey: hotkey,
                _exit_hotkey: exit_hotkey,
                _restart_hotkey: restart_hotkey,
                icons: rx,
                icon_requests,
                icon_loading: true,
                icon_error: None,
                icon_count: 0,
                start_timer: false,
                control,
                actor,
                preview,
                scenery,
                status,
                _status_font: status_font,
                area,
                actor_surface,
                objects_surface: None,
                moving_sprites: None,
                preview_surface: None,
                scenery_surface: None,
                timer: false,
                actor_uploaded: false,
                actor_clip: None,
                aim_mouse: RefCell::new(None),
                controls_enabled: false,
                layer_positions: [None; 3],
            };
            if show_panel {
                let _ = ShowWindow(platform.control.0, SW_SHOW);
            }
            platform.refresh_language();
            Ok(platform)
        }
    }

    pub fn dimensions(&self) -> (f32, f32) {
        (
            (self.area.rect.right - self.area.rect.left) as f32 / self.area.scale,
            (self.area.rect.bottom - self.area.rect.top) as f32 / self.area.scale,
        )
    }

    pub fn settings_page(&mut self, page: SettingsPage) {
        self.settings_window = None;
        self.settings_page = page;
    }
    pub fn set_area_inset(&mut self, inset: f32) -> Result<()> {
        self.area_inset = inset;
        self.refresh_geometry()
    }
    pub fn pause_ui(&mut self, visible: bool, expanded: bool) -> Result<()> {
        if visible {
            if self.pause_menu.is_none() {
                self.pause_menu = Some(pause_menu::PauseMenu::new()?);
            }
            let margin = (16.0 * self.area.scale) as i32;
            self.pause_menu.as_mut().unwrap().show(
                self.area.rect.left + margin,
                self.area.rect.top + margin,
                self.area.scale,
                expanded,
            )?;
        } else if let Some(menu) = &mut self.pause_menu {
            menu.hide();
        }
        Ok(())
    }
    pub fn running_game(&self, index: Option<usize>) {
        panel::set_running(index);
        self.status(if index.is_some() {
            Text::Playing
        } else {
            Text::Ready
        });
        unsafe {
            let _ = InvalidateRect(Some(self.control.0), None, false);
        }
    }
    pub fn game_title(&self, index: usize, direction: i32) {
        panel::set_game(self.control.0, index, direction);
    }
    pub fn language(&self) -> Language {
        locale::current()
    }
    fn refresh_language(&mut self) {
        locale::apply(self.configuration.language);
        panel::invalidate();
        for (id, key) in [
            (1, Text::Play),
            (2, Text::Hide),
            (3, Text::Close),
            (4, Text::Previous),
            (5, Text::NextGame),
            (6, Text::Settings),
        ] {
            if let Ok(child) = unsafe { GetDlgItem(Some(self.control.0), id) } {
                set_text(child, self.language().text(key));
            }
        }
        self.status(STATUS_TEXT.with(|v| v.get()));
        if let Some(menu) = &self.pause_menu {
            menu.refresh();
        }
        if let Ok(font) =
            panel::Font::status(unsafe { GetDpiForWindow(self.control.0) } as f32 / 96.0)
        {
            unsafe {
                SendMessageW(
                    self.status,
                    WM_SETFONT,
                    Some(WPARAM(font.0.0 as usize)),
                    Some(LPARAM(1)),
                );
            }
            self._status_font = font;
        }
        if let Some(form) = &mut self.settings_window {
            form.update();
            let _ = form.reflow();
        }
        unsafe {
            let _ = InvalidateRect(Some(self.control.0), None, false);
        }
    }
    pub fn set_moving_sprites(&mut self, groups: &[Vec<Primitive>]) -> Result<()> {
        self.moving_sprites = None;
        self.moving_sprites = Some(moving_sprites::MovingSprites::new(
            self.actor.0,
            groups,
            self.area.scale,
        )?);
        self.layer_positions[0] = None;
        self.layer_positions[1] = None;
        self.objects_surface = None;
        unsafe {
            let _ = ShowWindow(self.preview.0, SW_HIDE);
        }
        Ok(())
    }
    pub fn move_sprites(&mut self, positions: &[Point]) -> Result<()> {
        if let Some(sprites) = &mut self.moving_sprites {
            sprites.move_to(
                positions,
                POINT {
                    x: self.area.rect.left,
                    y: self.area.rect.top,
                },
                self.area.scale,
            )?;
        }
        Ok(())
    }
    /// Reuses one bitmap for all moving objects; transparent pixels remain click-through.
    pub fn draw_objects(&mut self, primitives: &[Primitive]) -> Result<()> {
        let scale = self.area.scale;
        let mut min = Point::new(f32::MAX, f32::MAX);
        let mut max = Point::default();
        for p in primitives {
            let (a, b) = renderer::primitive_bounds(p, self.dimensions().0, scale);
            min.x = min.x.min(a.x);
            min.y = min.y.min(a.y);
            max.x = max.x.max(b.x);
            max.y = max.y.max(b.y);
        }
        if primitives.is_empty() {
            self.layer_positions[0] = None;
            unsafe {
                let _ = ShowWindow(self.actor.0, SW_HIDE);
            }
            return Ok(());
        }
        // Quantize the crop to avoid reallocating the DIB for every subpixel movement.
        let left = ((min.x * scale - 2.0) / 32.0).floor().max(0.0) as i32 * 32;
        let top = ((min.y * scale - 2.0) / 32.0).floor().max(0.0) as i32 * 32;
        let right = (((max.x * scale + 2.0) / 32.0).ceil() as i32 * 32)
            .min(self.area.rect.right - self.area.rect.left);
        let bottom = (((max.y * scale + 2.0) / 32.0).ceil() as i32 * 32)
            .min(self.area.rect.bottom - self.area.rect.top);
        let (w, h) = (right - left, bottom - top);
        if w <= 0 || h <= 0 {
            self.layer_positions[0] = None;
            unsafe {
                let _ = ShowWindow(self.actor.0, SW_HIDE);
            }
            return Ok(());
        }
        if self
            .objects_surface
            .as_ref()
            .is_none_or(|s| s.size() != (w, h))
        {
            self.objects_surface = Some(Surface::new(w, h)?);
            unsafe {
                SetWindowRgn(self.actor.0, None, false);
            }
        }
        let surface = self.objects_surface.as_mut().unwrap();
        surface.scene(primitives, scale, Point::new(left as f32, top as f32));
        surface.present(
            self.actor.0,
            self.area.rect.left + left,
            self.area.rect.top + top,
        )?;
        self.layer_positions[0] = Some(Point::new(
            (self.area.rect.left + left) as f32,
            (self.area.rect.top + top) as f32,
        ));
        self.layer_positions[1] = None;
        unsafe {
            if IsIconic(self.actor.0).as_bool() || !IsWindowVisible(self.actor.0).as_bool() {
                let _ = ShowWindow(self.actor.0, SW_SHOWNOACTIVATE);
            }
            let _ = ShowWindow(self.preview.0, SW_HIDE);
        }
        Ok(())
    }
    pub fn status(&self, value: Text) {
        STATUS_TEXT.with(|v| v.set(value));
        let text = if matches!(value, Text::Playing | Text::Paused) {
            panel::running().map_or_else(
                || self.language().text(value).to_string(),
                |i| {
                    let name = self
                        .language()
                        .game_name(crate::shared::language::GAME_NAMES[i]);
                    if value == Text::Playing {
                        self.language().format(Text::NowPlaying, &[&name])
                    } else {
                        format!("{} · {}", name, self.language().text(value))
                    }
                },
            )
        } else {
            self.language().text(value).to_owned()
        };
        let wide: Vec<_> = text.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let _ = SetWindowTextW(self.status, PCWSTR(wide.as_ptr()));
        }
    }

    /// Only explicit Play requests may minimize other applications. Shell transitions are
    /// asynchronous: foreground events and a bounded polling timer complete the start.
    pub fn show_desktop(&self) -> Result<()> {
        desktop::show_desktop()?;
        unsafe {
            let _ = ShowWindow(self.control.0, SW_MINIMIZE);
            // The Play click explicitly authorizes focusing the desktop for this session.
            let _ = SetForegroundWindow(GetShellWindow());
        }
        Ok(())
    }

    /// Refresh geometry without activating an overlay or displacing another application.
    pub fn prepare_game(&mut self) -> Result<bool> {
        if !self.desktop_available() {
            self.status(Text::ShowDesktop);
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
            self.status(Text::ShowDesktop);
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
        self.area = Area::read(monitor, self.area_inset)?;
        self.reflow_panels()?;
        let size = (48.0 * self.area.scale).round() as i32;
        self.actor_surface = Surface::new(size, size)?;
        self.actor_uploaded = false;
        self.actor_clip = None;
        unsafe {
            SetWindowRgn(self.actor.0, None, false);
        }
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
        is_desktop_window(unsafe { GetForegroundWindow() })
    }

    pub fn set_icon(&mut self, icon: Option<&Icon>) {
        self.actor_surface.actor(icon);
        self.actor_uploaded = false;
    }
    pub fn keyboard_input(&self, enabled: bool) {
        GAME_KEYS.with(|v| v.set(enabled));
    }
    pub fn focus_game(&self) {
        // SAFETY: actor is a live window owned by this UI thread.
        unsafe {
            let _ = SetForegroundWindow(self.actor.0);
            let _ = SetFocus(Some(self.actor.0));
        }
    }
    pub fn capture(&self) {
        unsafe {
            SetCapture(self.actor.0);
            let _ = SetFocus(Some(self.actor.0));
        }
    }
    pub fn controls_enabled(&mut self, enabled: bool) {
        if self.controls_enabled != enabled {
            self.discard_game_input();
        }
        self.controls_enabled = enabled;
        if !enabled {
            self.aim_mouse.borrow_mut().take();
            AIM_MOUSE_ENABLED.with(|v| v.set(false));
        }
    }
    fn discard_game_input(&self) {
        EVENTS.with_borrow_mut(|queue| {
            queue.retain(|event| {
                !matches!(
                    event,
                    NativeEvent::Key(..) | NativeEvent::Mouse(..) | NativeEvent::RawMouse(..)
                )
            })
        });
    }
    pub fn input_foreground(&self) -> bool {
        self.controls_enabled && unsafe { GetForegroundWindow() } == self.actor.0
    }
    pub fn external_foreground(&self) -> bool {
        external_window(unsafe { GetForegroundWindow() })
    }
    pub fn aim_mouse(&self, enabled: bool) -> Result<()> {
        let enabled = enabled && self.input_foreground();
        if enabled && self.aim_mouse.borrow().is_none() {
            EVENTS.with_borrow_mut(|queue| {
                queue.retain(|event| {
                    !matches!(
                        event,
                        NativeEvent::RawMouse(..) | NativeEvent::Mouse(WM_MOUSEMOVE, _)
                    )
                })
            });
            self.aim_mouse
                .replace(Some(input::ForegroundMouse::new(self.actor.0)?));
        } else if !enabled {
            self.aim_mouse.borrow_mut().take();
        }
        AIM_MOUSE_ENABLED.with(|v| v.set(enabled));
        Ok(())
    }
    fn pointer_on_playground(&self, p: POINT) -> bool {
        if p.x < self.area.rect.left
            || p.x >= self.area.rect.right
            || p.y < self.area.rect.top
            || p.y >= self.area.rect.bottom
        {
            return false;
        }
        let root = unsafe { GetAncestor(WindowFromPoint(p), GA_ROOT) };
        self.playground_window(root)
    }
    fn playground_window(&self, root: HWND) -> bool {
        root == self.actor.0
            || root == self.scenery.0
            || root == self.preview.0
            || is_desktop_window(root)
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
        self.controls_enabled(false);
        self.moving_sprites = None;
        if let Some(menu) = &mut self.pause_menu {
            menu.hide();
        }
        self.layer_positions = [None; 3];
        self.stop_start();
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
        self.objects_surface = None;
    }
}

impl Platform {
    pub fn draw(&mut self, position: Point, radius: f32, dots: &[Dot]) -> Result<()> {
        let scale = self.area.scale;
        let x = self.area.rect.left + ((position.x - radius) * scale).round() as i32;
        let y = self.area.rect.top + ((position.y - radius) * scale).round() as i32;
        let size = (48.0 * scale).round() as i32;
        let clip = RECT {
            left: (self.area.rect.left - x).max(0),
            top: (self.area.rect.top - y).max(0),
            right: (self.area.rect.right - x).min(size),
            bottom: (self.area.rect.bottom - y).min(size),
        };
        self.layer_positions[0] = if clip.left < clip.right && clip.top < clip.bottom {
            Some(Point::new(x as f32, y as f32))
        } else {
            None
        };
        self.layer_positions[1] = None;
        if clip.left >= clip.right || clip.top >= clip.bottom {
            unsafe {
                if IsWindowVisible(self.actor.0).as_bool() {
                    let _ = ShowWindow(self.actor.0, SW_HIDE);
                }
            }
        } else {
            if self.actor_uploaded {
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
            if self.actor_clip != Some(clip) {
                unsafe {
                    let region = CreateRectRgn(clip.left, clip.top, clip.right, clip.bottom);
                    if SetWindowRgn(self.actor.0, Some(region), false) == 0 {
                        let _ = DeleteObject(region.into());
                    }
                }
                self.actor_clip = Some(clip);
            }
            unsafe {
                if IsIconic(self.actor.0).as_bool() || !IsWindowVisible(self.actor.0).as_bool() {
                    let _ = ShowWindow(self.actor.0, SW_SHOWNOACTIVATE);
                }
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
                self.layer_positions[1] = Some(Point::new(
                    (self.area.rect.left + left) as f32,
                    (self.area.rect.top + top) as f32,
                ));
                unsafe {
                    if IsIconic(self.preview.0).as_bool()
                        || !IsWindowVisible(self.preview.0).as_bool()
                    {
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
                if let Some(menu) = &self.pause_menu
                    && (message.hwnd == menu.window.0
                        || IsChild(menu.window.0, message.hwnd).as_bool())
                {
                    if message.message == WM_KEYDOWN && message.wParam.0 == VK_ESCAPE.0 as usize {
                        enqueue(NativeEvent::Hide);
                        continue;
                    }
                    if IsDialogMessageW(menu.window.0, &message).as_bool() {
                        continue;
                    }
                }
                if let Some(form) = &self.settings_window
                    && (message.hwnd == form.window.0
                        || IsChild(form.window.0, message.hwnd).as_bool())
                {
                    if message.message == WM_KEYDOWN && message.wParam.0 == VK_ESCAPE.0 as usize {
                        enqueue(if CAPTURING.with(|flag| flag.get()) {
                            NativeEvent::CancelShortcut
                        } else {
                            NativeEvent::CloseSettings
                        });
                        continue;
                    }
                    if IsDialogMessageW(form.window.0, &message).as_bool() {
                        continue;
                    }
                }
                if (message.hwnd == self.control.0
                    || IsChild(self.control.0, message.hwnd).as_bool())
                    && message.message == WM_KEYDOWN
                    && matches!(message.wParam.0, 37 | 39)
                {
                    enqueue(NativeEvent::Command(if message.wParam.0 == 37 {
                        4
                    } else {
                        5
                    }));
                    continue;
                }
                if (message.hwnd == self.control.0
                    || IsChild(self.control.0, message.hwnd).as_bool())
                    && IsDialogMessageW(self.control.0, &message).as_bool()
                {
                    continue;
                }
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
                if message.message == WM_INPUT && self.aim_mouse.borrow().is_some() {
                    // Batch motion without bypassing button, hotkey or cancellation messages.
                    // Wake messages carry no action; draining them avoids one render per raw packet.
                    for _ in 0..64 {
                        let mut next = MSG::default();
                        if !PeekMessageW(&mut next, None, 0, 0, PM_NOREMOVE).as_bool() {
                            break;
                        }
                        let motion = next.hwnd == self.actor.0
                            && matches!(next.message, WM_INPUT | WM_MOUSEMOVE);
                        let wake = next.hwnd == self.control.0 && next.message == EVENTS_READY;
                        if !motion && !wake {
                            break;
                        }
                        let _ = PeekMessageW(&mut next, None, 0, 0, PM_REMOVE);
                        DispatchMessageW(&next);
                    }
                }
            }
        }
    }

    fn pending_event(&mut self) -> Option<Event> {
        if QUIT_REQUESTED.with(|v| v.get()) {
            return Some(Event::Quit);
        }
        if EXTERNAL_FOCUS.with(|v| v.replace(false)) {
            self.controls_enabled(false);
            return Some(Event::ExternalFocus);
        }
        while let Some(event) = EVENTS.with_borrow_mut(|q| q.pop_front()) {
            return Some(match event {
                NativeEvent::Command(200) => Event::PauseToggle,
                NativeEvent::Command(201) => Event::Resume,
                NativeEvent::Command(202) => Event::GameSettings,
                NativeEvent::Command(203) => Event::Restart,
                NativeEvent::Command(204) => Event::Hide,
                NativeEvent::LanguageChanged => Event::LanguageChanged,
                NativeEvent::PanelTick => {
                    if let Some(direction) = panel::tick(self.control.0) {
                        return Some(Event::SelectGame(direction));
                    }
                    continue;
                }
                NativeEvent::Command(1) => {
                    panel::settle(self.control.0);
                    Event::Play
                }
                NativeEvent::Command(2) | NativeEvent::Hide => Event::Hide,
                NativeEvent::Command(104) => Event::Quit,
                NativeEvent::ClosePanel | NativeEvent::Command(3) => {
                    if self.tray.is_none() {
                        return Some(Event::Quit);
                    }
                    unsafe {
                        let _ = ShowWindow(self.control.0, SW_HIDE);
                    }
                    if let Some(tray) = &mut self.tray {
                        tray.notify_closed();
                    }
                    if self.start_timer {
                        return Some(Event::Hide);
                    }
                    continue;
                }
                NativeEvent::OpenPanel | NativeEvent::Command(100) => {
                    self.open_panel();
                    continue;
                }
                NativeEvent::Command(6 | 103) => {
                    self.open_settings();
                    if self.start_timer {
                        return Some(Event::Hide);
                    }
                    continue;
                }
                NativeEvent::Command(command @ (4 | 5)) => {
                    let direction = if command == 4 { -1 } else { 1 };
                    if panel::queue(direction) {
                        continue;
                    }
                    Event::SelectGame(direction)
                }
                NativeEvent::CloseSettings | NativeEvent::Command(16) => {
                    self.settings_window = None;
                    continue;
                }
                NativeEvent::Command(11) => {
                    if let Some(form) = &self.settings_window {
                        form.cancel_capture();
                        return Some(Event::SaveSettings(form.draft));
                    }
                    continue;
                }
                NativeEvent::Command(12) => {
                    if let Some(form) = &mut self.settings_window {
                        form.defaults();
                    }
                    continue;
                }
                NativeEvent::Command(13) => {
                    if let Some(form) = &self.settings_window {
                        form.capture();
                    }
                    continue;
                }
                NativeEvent::Command(17) => {
                    if let Some(form) = &mut self.settings_window {
                        form.cycle_language();
                    }
                    continue;
                }
                NativeEvent::Command(command @ (14 | 15)) => {
                    if let Some(form) = &mut self.settings_window {
                        form.toggle((command - 14) as usize);
                    }
                    continue;
                }
                NativeEvent::Shortcut(shortcut) => {
                    if let Some(form) = &mut self.settings_window {
                        form.draft.shortcut = shortcut;
                        form.cancel_capture();
                    }
                    continue;
                }
                NativeEvent::CancelShortcut => {
                    if let Some(form) = &self.settings_window {
                        form.cancel_capture();
                    }
                    continue;
                }
                NativeEvent::TrayMenu => {
                    let active = self.layer_positions[2].is_some();
                    let command = self.tray.as_ref().map_or(0, |tray| tray.menu(active));
                    TRAY_MENU_PENDING.with(|v| v.set(false));
                    if QUIT_REQUESTED.with(|v| v.get()) || command == 104 {
                        return Some(Event::Quit);
                    }
                    // TrackPopupMenu returns the selection directly; never enqueue a duplicate WM_COMMAND.
                    match command {
                        100 => self.open_panel(),
                        101 => {
                            panel::settle(self.control.0);
                            return Some(Event::Toggle);
                        }
                        102 => return Some(Event::Restart),
                        103 => self.open_settings(),
                        _ => {}
                    }
                    continue;
                }
                NativeEvent::RecreateTray => {
                    if let Some(tray) = &self.tray {
                        let _ = tray.add();
                    }
                    return Some(Event::DesktopChanged);
                }
                NativeEvent::Command(102) => Event::Restart,
                NativeEvent::Command(101) => {
                    panel::settle(self.control.0);
                    Event::Toggle
                }
                NativeEvent::Toggle => {
                    if CAPTURING.with(|flag| flag.get()) {
                        enqueue(NativeEvent::Shortcut(self.configuration.shortcut));
                        continue;
                    }
                    panel::settle(self.control.0);
                    Event::Toggle
                }
                NativeEvent::Command(_) => continue,
                NativeEvent::Suspend(value) => Event::Suspend(value),
                NativeEvent::Restart => Event::Restart,
                NativeEvent::Key(key, down) => {
                    if !self.input_foreground() {
                        continue;
                    }
                    Event::Key(key, down)
                }
                NativeEvent::GameFocus(focused) => {
                    if !focused {
                        self.aim_mouse.borrow_mut().take();
                        AIM_MOUSE_ENABLED.with(|v| v.set(false));
                    }
                    Event::GameFocus(focused)
                }
                NativeEvent::Cancel => Event::Cancel,
                NativeEvent::Tick => Event::Tick,
                NativeEvent::Foreground => Event::Foreground,
                NativeEvent::Environment => Event::Environment,
                NativeEvent::StartPoll => Event::StartPoll,
                NativeEvent::Icons => match self.icons.try_recv() {
                    Ok((icons, error)) => {
                        self.icon_loading = false;
                        self.icon_error = error;
                        self.icon_count = icons.len();
                        Event::Icons(icons)
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.icon_loading = false;
                        self.icon_error = Some(E_FAIL.0);
                        continue;
                    }
                    Err(mpsc::TryRecvError::Empty) => continue,
                },
                NativeEvent::RawMouse(mut sample, mut cursor) => {
                    EVENTS.with_borrow_mut(|queue| {
                        while let Some(NativeEvent::RawMouse(next, point)) = queue.front() {
                            sample.moved |= next.moved;
                            sample.wheel = sample.wheel.saturating_add(next.wheel);
                            cursor = *point;
                            queue.pop_front();
                        }
                    });
                    if !self.input_foreground() || self.aim_mouse.borrow().is_none() {
                        continue;
                    }
                    let point = Point::new(cursor.x as f32, cursor.y as f32);
                    let changed = self.aim_mouse.borrow_mut().as_mut().unwrap().observe(point);
                    if !self.pointer_on_playground(cursor) {
                        continue;
                    }
                    let position = if sample.moved && changed {
                        Some(Point::new(
                            (cursor.x - self.area.rect.left) as f32 / self.area.scale,
                            (cursor.y - self.area.rect.top) as f32 / self.area.scale,
                        ))
                    } else {
                        None
                    };
                    if position.is_none() && sample.wheel == 0 {
                        continue;
                    }
                    Event::AimInput {
                        position,
                        wheel: sample.wheel,
                    }
                }
                NativeEvent::Mouse(message, p) => {
                    if !self.input_foreground() {
                        continue;
                    }
                    if message == WM_MOUSEMOVE && self.aim_mouse.borrow().is_some() {
                        continue;
                    }
                    let point = Point::new(
                        (p.x - self.area.rect.left) as f32 / self.area.scale,
                        (p.y - self.area.rect.top) as f32 / self.area.scale,
                    );
                    match message {
                        WM_LBUTTONDBLCLK => Event::DoubleDown(point),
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
    fn clear_scene(&mut self) {
        self.layer_positions[2] = None;
        self.scenery_surface = None;
        // SAFETY: the scenery HWND is owned by this UI thread; clearing never activates it.
        unsafe {
            let _ = ShowWindow(self.scenery.0, SW_HIDE);
        }
    }
    pub fn set_scene(&mut self, primitives: &[Primitive]) -> Result<()> {
        if primitives.is_empty() {
            self.clear_scene();
            return Ok(());
        }
        let mut min = Point::new(f32::MAX, f32::MAX);
        let mut max = Point::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
        for primitive in primitives {
            let (a, b) =
                renderer::primitive_bounds(primitive, self.dimensions().0, self.area.scale);
            min.x = min.x.min(a.x);
            min.y = min.y.min(a.y);
            max.x = max.x.max(b.x);
            max.y = max.y.max(b.y);
        }
        let scale = self.area.scale;
        let left = ((min.x * scale).floor() as i32 - 2).max(0);
        let top = ((min.y * scale).floor() as i32 - 2).max(0);
        let right =
            ((max.x * scale).ceil() as i32 + 2).min(self.area.rect.right - self.area.rect.left);
        let bottom =
            ((max.y * scale).ceil() as i32 + 2).min(self.area.rect.bottom - self.area.rect.top);
        if right <= left || bottom <= top {
            self.clear_scene();
            return Ok(());
        }
        let mut surface = Surface::new(right - left, bottom - top)?;
        surface.scene(primitives, scale, Point::new(left as f32, top as f32));
        surface.present(
            self.scenery.0,
            self.area.rect.left + left,
            self.area.rect.top + top,
        )?;
        self.scenery_surface = Some(surface);
        self.layer_positions[2] = Some(Point::new(
            (self.area.rect.left + left) as f32,
            (self.area.rect.top + top) as f32,
        ));
        unsafe {
            if IsIconic(self.scenery.0).as_bool() || !IsWindowVisible(self.scenery.0).as_bool() {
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
pub fn preview_language(language: Language) {
    locale::apply(match language {
        Language::Chinese => crate::shared::language::LanguageChoice::Chinese,
        Language::English => crate::shared::language::LanguageChoice::English,
    });
}
#[cfg(test)]
pub fn export_scene_preview(primitives: &[Primitive], dots: &[Dot]) {
    let mut surface = Surface::new(1280, 720).unwrap();
    surface.scene(primitives, 1.0, Point::default());
    surface.overlay_dots(dots, 1.0, 0, 0);
    surface.save_bmp("target/game-preview.bmp").unwrap();
}

impl Platform {
    fn open_panel(&self) {
        unsafe {
            let _ = ShowWindow(self.control.0, SW_RESTORE);
            let _ = SetForegroundWindow(self.control.0);
        }
    }
    fn open_settings(&mut self) {
        self.open_settings_for(self.settings_page);
    }
    pub fn game_settings(&mut self, page: SettingsPage) {
        self.settings_window = None;
        self.open_settings_for(page);
    }
    fn open_settings_for(&mut self, page: SettingsPage) {
        if self
            .settings_window
            .as_ref()
            .is_some_and(|form| form.page.title != page.title)
        {
            self.settings_window = None;
        }
        panel::settle(self.control.0);
        let previous = self.language();
        self.refresh_language();
        if previous != self.language() {
            enqueue(NativeEvent::LanguageChanged);
        }
        if let Some(form) = &self.settings_window {
            unsafe {
                let _ = SetForegroundWindow(form.window.0);
            }
            return;
        }
        match SettingsWindow::new(self.control.0, self.configuration, page) {
            Ok(form) => self.settings_window = Some(form),
            Err(_) => self.status(Text::SettingsUnavailable),
        }
    }
    pub fn save_settings(
        &mut self,
        candidate: Settings,
        persist: impl FnOnce() -> std::io::Result<()>,
    ) -> bool {
        let reserved = if candidate.shortcut == EXIT_SHORTCUT {
            Some(self.language().format(
                Text::Reserved,
                &[&"Ctrl+Alt+Q", &self.language().text(Text::Exit)],
            ))
        } else if candidate.shortcut == RESTART_SHORTCUT {
            Some(self.language().format(
                Text::Reserved,
                &[&"Ctrl+Alt+R", &self.language().text(Text::Restart)],
            ))
        } else {
            None
        };
        if let Some(message) = reserved {
            if let Some(form) = &self.settings_window {
                form.error(&message);
            }
            return false;
        }
        let changed = self
            ._hotkey
            .as_ref()
            .is_none_or(|key| key.shortcut != candidate.shortcut);
        let mut replacement = None;
        if changed {
            let id = if self._hotkey.as_ref().is_some_and(|key| key.id == 1) {
                2
            } else {
                1
            };
            match Hotkey::register(self.control.0, id, candidate.shortcut) {
                Ok(key) => replacement = Some(key),
                Err(_) => {
                    if let Some(form) = &self.settings_window {
                        form.error(self.language().text(Text::ShortcutInUse));
                    }
                    return false;
                }
            }
        }
        if persist().is_err() {
            if let Some(form) = &self.settings_window {
                form.error(self.language().text(Text::SaveFailed));
            }
            return false; // A temporary hotkey is automatically unregistered; the old one stays live.
        }
        if changed {
            self._hotkey = replacement;
        }
        self.configuration = candidate;
        panel::settle(self.control.0);
        self.refresh_language();
        panel::set_shortcut(&candidate.shortcut.label());
        unsafe {
            let _ = InvalidateRect(Some(self.control.0), None, false);
        }
        self.settings_window = None;
        true
    }
    /// Restore only the last requested layers; Hide clears their positions before native calls.
    /// Cached pixels and positions survive Shell hiding/minimization, without replaying gameplay.
    pub fn restore_layers(&self) -> Result<()> {
        if let Some(sprites) = &self.moving_sprites {
            sprites.restore()?;
        }
        let surfaces = [
            Some(self.objects_surface.as_ref().unwrap_or(&self.actor_surface)),
            self.preview_surface.as_ref(),
            self.scenery_surface.as_ref(),
        ];
        for (i, hwnd) in [self.actor.0, self.preview.0, self.scenery.0]
            .into_iter()
            .enumerate()
        {
            if let (Some(at), Some(surface)) = (self.layer_positions[i], surfaces[i]) {
                // SAFETY: all HWNDs and surfaces are owned by this UI thread; no activation is requested.
                unsafe {
                    if IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
                        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                        surface.present(hwnd, at.x as i32, at.y as i32)?;
                    }
                }
            }
        }
        Ok(())
    }
    pub fn sync_layers(&self) {
        struct Order {
            overlays: Vec<HWND>,
            anchor: Option<HWND>,
        }
        unsafe extern "system" fn visit(hwnd: HWND, parameter: LPARAM) -> windows::core::BOOL {
            // SAFETY: EnumWindows calls synchronously; parameter points to its live stack context.
            unsafe {
                let order = &mut *(parameter.0 as *mut Order);
                if order.overlays.contains(&hwnd)
                    || !IsWindowVisible(hwnd).as_bool()
                    || IsIconic(hwnd).as_bool()
                    || GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0
                {
                    return true.into();
                }
                let mut name = [0u16; 128];
                let len = GetClassNameW(hwnd, &mut name);
                let class = String::from_utf16_lossy(&name[..len as usize]);
                // Never choose a hidden/cloaked application's Z-order slot beneath the desktop.
                if matches!(class.as_str(), "Progman" | "WorkerW") {
                    return false.into();
                }
                if !matches!(class.as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
                    order.anchor = Some(hwnd);
                }
                true.into()
            }
        }
        unsafe {
            let mut order = Order {
                overlays: vec![
                    self.actor.0,
                    self.preview.0,
                    self.scenery.0,
                    self.pause_menu
                        .as_ref()
                        .map_or(HWND::default(), |m| m.window.0),
                ],
                anchor: None,
            };
            if let Some(sprites) = &self.moving_sprites {
                order.overlays.extend(sprites.handles());
            }
            let _ = EnumWindows(Some(visit), LPARAM((&mut order as *mut Order) as isize));
            // Each insertion follows the lowest ordinary window. Last inserted is the top sprite.
            let sprites = self
                .moving_sprites
                .as_ref()
                .map(|s| s.handles().collect::<Vec<_>>())
                .unwrap_or_default();
            for hwnd in [self.scenery.0, self.preview.0]
                .into_iter()
                .chain(sprites)
                .chain([self.actor.0, order.overlays[3]])
            {
                if hwnd.is_invalid() {
                    continue;
                }
                let _ = SetWindowPos(
                    hwnd,
                    Some(order.anchor.unwrap_or(HWND_TOP)),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }
    pub fn refresh_geometry(&mut self) -> Result<()> {
        let monitor = unsafe {
            MonitorFromPoint(
                POINT {
                    x: self.area.rect.left,
                    y: self.area.rect.top,
                },
                MONITOR_DEFAULTTONEAREST,
            )
        };
        self.area = Area::read(monitor, self.area_inset)?;
        self.reflow_panels()?;
        let size = (48.0 * self.area.scale).round() as i32;
        self.actor_surface = Surface::new(size, size)?;
        self.actor_uploaded = false;
        self.actor_clip = None;
        unsafe {
            SetWindowRgn(self.actor.0, None, false);
        }
        Ok(())
    }
}

impl Platform {
    fn reflow_panels(&mut self) -> Result<()> {
        unsafe {
            let scale = GetDpiForWindow(self.control.0) as f32 / 96.0;
            panel::round_window(self.control.0, scale)?;
            for (id, x, y, w, h) in [
                (1, 20., 152., 140., 38.),
                (2, 170., 152., 130., 38.),
                (3, 274., 20., 26., 26.),
                (6, 240., 20., 26., 26.),
                (4, 24., 86., 28., 28.),
                (5, 268., 86., 28., 28.),
            ] {
                if let Ok(child) = GetDlgItem(Some(self.control.0), id) {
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
            let rect = panel::rect(scale, 20., 204., 280., 20.);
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
            self._status_font = font;
            if let Some(form) = &mut self.settings_window {
                form.reflow()?;
            }
        }
        Ok(())
    }
}
