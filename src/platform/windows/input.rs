use crate::shared::Point;
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, POINT},
        UI::{
            Input::*,
            WindowsAndMessaging::{GetCursorPos, RI_MOUSE_WHEEL},
        },
    },
    core::Result,
};
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct MouseSample {
    pub moved: bool,
    pub wheel: i32,
}
struct PointerTracker {
    last_position: Point,
}
impl PointerTracker {
    fn observe(&mut self, point: Point) -> bool {
        let changed = self.last_position != point;
        self.last_position = point;
        changed
    }
}
/// Foreground-only registration. No capture, cursor lock, background sink or hook.
pub(super) struct ForegroundMouse {
    tracker: PointerTracker,
}
impl ForegroundMouse {
    pub fn new(window: HWND) -> Result<Self> {
        let mut point = POINT::default();
        // SAFETY: the registration targets an owned window; the point is a valid output buffer.
        unsafe {
            GetCursorPos(&mut point)?;
            RegisterRawInputDevices(
                &[RAWINPUTDEVICE {
                    usUsagePage: 1,
                    usUsage: 2,
                    dwFlags: RAWINPUTDEVICE_FLAGS(0),
                    hwndTarget: window,
                }],
                std::mem::size_of::<RAWINPUTDEVICE>() as u32,
            )?;
        }
        Ok(Self {
            tracker: PointerTracker {
                last_position: Point::new(point.x as f32, point.y as f32),
            },
        })
    }
    pub fn observe(&mut self, point: Point) -> bool {
        self.tracker.observe(point)
    }
}
impl Drop for ForegroundMouse {
    fn drop(&mut self) {
        // SAFETY: this guard owns the process's mouse registration; REMOVE requires a null target.
        unsafe {
            let _ = RegisterRawInputDevices(
                &[RAWINPUTDEVICE {
                    usUsagePage: 1,
                    usUsage: 2,
                    dwFlags: RIDEV_REMOVE,
                    hwndTarget: HWND::default(),
                }],
                std::mem::size_of::<RAWINPUTDEVICE>() as u32,
            );
        }
    }
}
pub(super) fn read(lp: LPARAM) -> Option<MouseSample> {
    let mut raw = RAWINPUT::default();
    let mut size = std::mem::size_of::<RAWINPUT>() as u32;
    // SAFETY: WM_INPUT provides a live packet; inspect the mouse union only after checking its type.
    unsafe {
        let count = GetRawInputData(
            HRAWINPUT(lp.0 as *mut _),
            RID_INPUT,
            Some((&mut raw as *mut RAWINPUT).cast()),
            &mut size,
            std::mem::size_of::<RAWINPUTHEADER>() as u32,
        );
        if count == u32::MAX
            || count
                < std::mem::size_of::<RAWINPUTHEADER>() as u32
                    + std::mem::size_of::<RAWMOUSE>() as u32
            || raw.header.dwType != RIM_TYPEMOUSE.0
        {
            return None;
        }
        let mouse = raw.data.mouse;
        Some(MouseSample {
            moved: mouse.usFlags.0 & MOUSE_MOVE_ABSOLUTE.0 != 0
                || mouse.lLastX != 0
                || mouse.lLastY != 0,
            wheel: if mouse.Anonymous.Anonymous.usButtonFlags & RI_MOUSE_WHEEL as u16 != 0 {
                mouse.Anonymous.Anonymous.usButtonData as i16 as i32
            } else {
                0
            },
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stationary_pointer_does_not_override_keyboard_aim() {
        let mut mouse = PointerTracker {
            last_position: Point::new(100.0, 200.0),
        };
        assert!(!mouse.observe(Point::new(100.0, 200.0)));
        assert!(mouse.observe(Point::new(101.0, 200.0)));
        assert!(!mouse.observe(Point::new(101.0, 200.0)));
    }
}
