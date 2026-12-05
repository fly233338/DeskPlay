use super::{
    Window, create_window,
    renderer::{self, Surface},
};
use crate::shared::{Point, Primitive};
use windows::{
    Win32::{Foundation::*, Graphics::Gdi::SetWindowRgn, UI::WindowsAndMessaging::*},
    core::{Result, w},
};
struct Sprite {
    hwnd: HWND,
    _owned: Option<Window>,
    surface: Surface,
    offset: Point,
    at: Option<POINT>,
}
/// Cached small layered windows. The first borrows the existing input window;
/// remaining objects are click-through and owned for the active session only.
pub(super) struct MovingSprites {
    sprites: Vec<Sprite>,
}
impl MovingSprites {
    pub fn new(actor: HWND, groups: &[Vec<Primitive>], scale: f32) -> Result<Self> {
        let mut sprites = Vec::with_capacity(groups.len());
        for (i, group) in groups.iter().enumerate() {
            let mut lo = Point::new(f32::MAX, f32::MAX);
            let mut hi = Point::new(f32::MIN, f32::MIN);
            for primitive in group {
                let (a, b) = renderer::primitive_bounds(primitive, 4096.0, scale);
                lo.x = lo.x.min(a.x);
                lo.y = lo.y.min(a.y);
                hi.x = hi.x.max(b.x);
                hi.y = hi.y.max(b.y);
            }
            let left = (lo.x * scale).floor() - 2.0;
            let top = (lo.y * scale).floor() - 2.0;
            let width = ((hi.x * scale).ceil() - left + 2.0).max(1.0) as i32;
            let height = ((hi.y * scale).ceil() - top + 2.0).max(1.0) as i32;
            let owned = if i == 0 {
                None
            } else {
                Some(create_window(
                    w!("DeskPlay Sprite"),
                    WS_POPUP,
                    WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
                    RECT {
                        right: width,
                        bottom: height,
                        ..Default::default()
                    },
                )?)
            };
            let hwnd = owned.as_ref().map_or(actor, |w| w.0);
            // SAFETY: each HWND is live and owned or borrowed on this UI thread.
            unsafe {
                SetWindowRgn(hwnd, None, false);
            }
            let mut surface = Surface::new(width, height)?;
            surface.scene(group, scale, Point::new(left, top));
            sprites.push(Sprite {
                hwnd,
                _owned: owned,
                surface,
                offset: Point::new(left, top),
                at: None,
            });
        }
        Ok(Self { sprites })
    }
    pub fn handles(&self) -> impl Iterator<Item = HWND> + '_ {
        self.sprites.iter().map(|s| s.hwnd)
    }
    pub fn move_to(&mut self, positions: &[Point], origin: POINT, scale: f32) -> Result<()> {
        assert_eq!(positions.len(), self.sprites.len());
        for (sprite, p) in self.sprites.iter_mut().zip(positions) {
            let at = POINT {
                x: origin.x + (p.x * scale + sprite.offset.x).round() as i32,
                y: origin.y + (p.y * scale + sprite.offset.y).round() as i32,
            };
            if sprite.at.is_none() {
                sprite.surface.present(sprite.hwnd, at.x, at.y)?;
            } else if sprite.at.is_some_and(|old| old.x != at.x || old.y != at.y) {
                // Reposition the compositor's cached bitmap; no pixel upload or rasterization.
                unsafe {
                    SetWindowPos(
                        sprite.hwnd,
                        None,
                        at.x,
                        at.y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    )?;
                }
            }
            sprite.at = Some(at);
            unsafe {
                if IsIconic(sprite.hwnd).as_bool() || !IsWindowVisible(sprite.hwnd).as_bool() {
                    let _ = ShowWindow(sprite.hwnd, SW_SHOWNOACTIVATE);
                }
            }
        }
        Ok(())
    }
    pub fn restore(&self) -> Result<()> {
        for sprite in &self.sprites {
            if let Some(at) = sprite.at {
                unsafe {
                    if IsIconic(sprite.hwnd).as_bool() || !IsWindowVisible(sprite.hwnd).as_bool() {
                        let _ = ShowWindow(sprite.hwnd, SW_SHOWNOACTIVATE);
                        sprite.surface.present(sprite.hwnd, at.x, at.y)?;
                    }
                }
            }
        }
        Ok(())
    }
    #[cfg(test)]
    pub fn pixel_count(&self) -> usize {
        self.sprites
            .iter()
            .map(|s| {
                let (w, h) = s.surface.size();
                (w * h) as usize
            })
            .sum()
    }
}
