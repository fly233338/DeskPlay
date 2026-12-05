use crate::shared::{Dot, Icon};
use windows::{
    Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*},
    core::Result,
};

pub struct Bitmap {
    pub handle: HBITMAP,
}
impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: this object uniquely owns a bitmap which is no longer selected in a DC.
        unsafe {
            let _ = DeleteObject(self.handle.into());
        }
    }
}

pub struct Surface {
    pub(super) dc: HDC,
    previous: HGDIOBJ,
    _bitmap: Bitmap,
    pixels: *mut u32,
    width: i32,
    height: i32,
}

impl Surface {
    pub fn new(width: i32, height: i32) -> Result<Self> {
        // SAFETY: dimensions are positive and bounded by the monitor. The DIB stays owned
        // until after the DC selection is restored in Drop; pixels never escape this type.
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return Err(windows::core::Error::from_thread());
            }
            let info = bitmap_info(width, height);
            let mut bits = std::ptr::null_mut();
            let bitmap = match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)
            {
                Ok(handle) => Bitmap { handle },
                Err(e) => {
                    let _ = DeleteDC(dc);
                    return Err(e);
                }
            };
            let previous = SelectObject(dc, bitmap.handle.into());
            Ok(Self {
                dc,
                previous,
                _bitmap: bitmap,
                pixels: bits.cast(),
                width,
                height,
            })
        }
    }

    fn pixels(&mut self) -> &mut [u32] {
        // SAFETY: the DIB allocation contains width * height BGRA pixels, uniquely borrowed.
        unsafe { std::slice::from_raw_parts_mut(self.pixels, (self.width * self.height) as usize) }
    }

    pub fn clear(&mut self) {
        self.pixels().fill(0);
    }

    fn circle(&mut self, x: f32, y: f32, radius: f32, color: u32) {
        let width = self.width;
        let height = self.height;
        let pixels = self.pixels();
        for py in
            ((y - radius).floor() as i32).max(0)..=((y + radius).ceil() as i32).min(height - 1)
        {
            for px in
                ((x - radius).floor() as i32).max(0)..=((x + radius).ceil() as i32).min(width - 1)
            {
                let coverage = (radius + 0.5 - (px as f32 + 0.5 - x).hypot(py as f32 + 0.5 - y))
                    .clamp(0.0, 1.0);
                if coverage > 0.0 {
                    let channel =
                        |shift: u32| (((color >> shift) & 255u32) as f32 * coverage).round() as u32;
                    pixels[(py * width + px) as usize] =
                        channel(24) << 24 | channel(16) << 16 | channel(8) << 8 | channel(0);
                }
            }
        }
    }

    pub fn actor(&mut self, icon: Option<&Icon>) {
        self.clear();
        let size = self.width;
        self.circle(
            size as f32 / 2.0,
            size as f32 / 2.0,
            size as f32 / 2.0 - 1.0,
            0xff_e9_8a_3b,
        );
        if let Some(icon) = icon {
            let inset = (size as f32 * 0.08) as i32;
            let extent = size - 2 * inset;
            let pixels = self.pixels();
            for y in 0..extent {
                for x in 0..extent {
                    let source = icon.pixels[(y as usize * icon.height / extent as usize)
                        * icon.width
                        + x as usize * icon.width / extent as usize];
                    let alpha = source >> 24;
                    let dst = &mut pixels[((y + inset) * size + x + inset) as usize];
                    // Shell returns premultiplied BGRA. Composite over the visible circular hit target.
                    let inv = 255 - alpha;
                    let r = ((source >> 16) & 255) + ((*dst >> 16) & 255) * inv / 255;
                    let g = ((source >> 8) & 255) + ((*dst >> 8) & 255) * inv / 255;
                    let b = (source & 255) + (*dst & 255) * inv / 255;
                    let a = alpha + (*dst >> 24) * inv / 255;
                    *dst = a << 24 | r.min(255) << 16 | g.min(255) << 8 | b.min(255);
                }
            }
        } else {
            self.circle(
                size as f32 * 0.35,
                size as f32 * 0.3,
                size as f32 * 0.08,
                0xff_ff_cc_86,
            );
        }
    }

    pub fn dots(&mut self, dots: &[Dot], scale: f32, left: i32, top: i32) {
        self.clear();
        for dot in dots {
            self.circle(
                dot.center.x * scale - left as f32,
                dot.center.y * scale - top as f32,
                dot.radius * scale,
                dot.color,
            );
        }
    }

    pub fn present(&self, hwnd: HWND, x: i32, y: i32) -> Result<()> {
        let dest = POINT { x, y };
        let size = SIZE {
            cx: self.width,
            cy: self.height,
        };
        let origin = POINT::default();
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
            BlendFlags: 0,
        };
        // SAFETY: DC and pixels remain valid for this synchronous call; HWND is UI-thread owned.
        unsafe {
            UpdateLayeredWindow(
                hwnd,
                None,
                Some(&dest),
                Some(&size),
                Some(self.dc),
                Some(&origin),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: restore the borrowed object before deleting the DC and owned bitmap.
        unsafe {
            SelectObject(self.dc, self.previous);
            let _ = DeleteDC(self.dc);
        }
    }
}

pub fn bitmap_info(width: i32, height: i32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[cfg(test)]
impl Surface {
    pub fn save_bmp(&mut self, path: &str) -> std::io::Result<()> {
        use std::io::Write;
        // Complete queued GDI writes before reading the DIB for this offline UI preview.
        unsafe {
            let _ = GdiFlush();
        }
        let length = (self.width * self.height * 4) as u32;
        let mut file = std::fs::File::create(path)?;
        file.write_all(b"BM")?;
        file.write_all(&(54 + length).to_le_bytes())?;
        file.write_all(&[0; 4])?;
        file.write_all(&54u32.to_le_bytes())?;
        file.write_all(&40u32.to_le_bytes())?;
        file.write_all(&self.width.to_le_bytes())?;
        file.write_all(&(-self.height).to_le_bytes())?;
        file.write_all(&1u16.to_le_bytes())?;
        file.write_all(&32u16.to_le_bytes())?;
        file.write_all(&[0; 24])?;
        for pixel in self.pixels() {
            file.write_all(&pixel.to_le_bytes())?;
        }
        Ok(())
    }
}
