use crate::shared::Point;
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM},
        UI::Input::*,
    },
    core::Result,
};

pub(super) enum Motion {
    Relative(Point),
    Absolute,
}
pub(super) struct RelativeMouse {
    pub position: Point,
}
impl RelativeMouse {
    pub fn new(window: HWND, position: Point) -> Result<Self> {
        let device = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2,
            dwFlags: RAWINPUTDEVICE_FLAGS(0),
            hwndTarget: window,
        };
        // SAFETY: receive foreground mouse input only for this owned window, during capture.
        unsafe {
            RegisterRawInputDevices(&[device], std::mem::size_of::<RAWINPUTDEVICE>() as u32)?;
        }
        Ok(Self { position })
    }
    pub fn advance(&mut self, delta: Point, scale: f32) -> Point {
        self.position.x += delta.x / scale;
        self.position.y += delta.y / scale;
        self.position
    }
}
impl Drop for RelativeMouse {
    fn drop(&mut self) {
        let device = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2,
            dwFlags: RIDEV_REMOVE,
            hwndTarget: HWND::default(),
        };
        // SAFETY: this guard owns the process's temporary mouse registration; REMOVE requires a null target.
        unsafe {
            let _ =
                RegisterRawInputDevices(&[device], std::mem::size_of::<RAWINPUTDEVICE>() as u32);
        }
    }
}
pub(super) fn read(lp: LPARAM) -> Option<Motion> {
    let mut raw = RAWINPUT::default();
    let mut size = std::mem::size_of::<RAWINPUT>() as u32;
    // SAFETY: WM_INPUT supplies a valid packet handle. The stack buffer is aligned and bounded;
    // only the mouse union member is read after checking its header type and returned length.
    unsafe {
        let read = GetRawInputData(
            HRAWINPUT(lp.0 as *mut _),
            RID_INPUT,
            Some((&mut raw as *mut RAWINPUT).cast()),
            &mut size,
            std::mem::size_of::<RAWINPUTHEADER>() as u32,
        );
        if read == u32::MAX
            || read
                < std::mem::size_of::<RAWINPUTHEADER>() as u32
                    + std::mem::size_of::<RAWMOUSE>() as u32
            || raw.header.dwType != RIM_TYPEMOUSE.0
        {
            return None;
        }
        let mouse = raw.data.mouse;
        if mouse.usFlags.0 & MOUSE_MOVE_ABSOLUTE.0 != 0 {
            Some(Motion::Absolute)
        } else {
            Some(Motion::Relative(Point::new(
                mouse.lLastX as f32,
                mouse.lLastY as f32,
            )))
        }
    }
}
