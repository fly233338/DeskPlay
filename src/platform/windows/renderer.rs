use crate::shared::{Dot, Icon, Point, Primitive};
use windows::{
    Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*},
    core::Result,
};

pub fn font_face() -> windows::core::PCWSTR {
    match super::locale::current() {
        crate::shared::language::Language::Chinese => windows::core::w!("Microsoft YaHei UI"),
        crate::shared::language::Language::English => windows::core::w!("Segoe UI"),
    }
}
type TextMeasure = (String, i32, i32, crate::shared::language::Language, Point);
thread_local! {static TEXT_MEASURES:std::cell::RefCell<std::collections::VecDeque<TextMeasure>>=const {std::cell::RefCell::new(std::collections::VecDeque::new())};}
pub fn text_extent(text: &str, size: f32, width: f32) -> Point {
    let height = size.round().max(1.0) as i32;
    let width = width.floor().max(1.0) as i32;
    let language = super::locale::current();
    if let Some(found) = TEXT_MEASURES.with_borrow(|cache| {
        cache
            .iter()
            .find(|(s, h, w, l, _)| s == text && *h == height && *w == width && *l == language)
            .map(|v| v.4)
    }) {
        return found;
    }
    let Ok(surface) = Surface::new(1, 1) else {
        return Point::default();
    };
    // SAFETY: the temporary font is restored before deletion, and DrawText only measures.
    let extent = unsafe {
        let font = CreateFontW(
            -height,
            0,
            0,
            0,
            600,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            0,
            font_face(),
        );
        let previous = SelectObject(surface.dc, font.into());
        let mut bounds = RECT {
            right: width,
            ..Default::default()
        };
        let mut chars: Vec<_> = text.encode_utf16().collect();
        DrawTextW(
            surface.dc,
            &mut chars,
            &mut bounds,
            DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX,
        );
        SelectObject(surface.dc, previous);
        let _ = DeleteObject(font.into());
        Point::new((bounds.right + 1) as f32, (bounds.bottom + 1) as f32)
    };
    TEXT_MEASURES.with_borrow_mut(|cache| {
        if cache.len() == 64 {
            cache.pop_front();
        }
        cache.push_back((text.into(), height, width, language, extent));
    });
    extent
}
pub fn primitive_bounds(primitive: &Primitive, available_width: f32, scale: f32) -> (Point, Point) {
    let x = if let Primitive::Text { at, .. } = primitive {
        at.x
    } else {
        0.0
    };
    primitive.bounds(|text, size| {
        let p = text_extent(text, size * scale, (available_width - x).max(1.0) * scale);
        Point::new(p.x / scale, p.y / scale)
    })
}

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
                    blend(&mut pixels[(py * width + px) as usize], color, coverage);
                }
            }
        }
    }

    fn ring(&mut self, p: Point, radius: f32, color: u32, stroke: f32) {
        if stroke <= 0.0 {
            self.circle(p.x, p.y, radius, color);
            return;
        }
        let width = self.width;
        let height = self.height;
        for y in
            ((p.y - radius - 1.0) as i32).max(0)..=((p.y + radius + 1.0) as i32).min(height - 1)
        {
            for x in
                ((p.x - radius - 1.0) as i32).max(0)..=((p.x + radius + 1.0) as i32).min(width - 1)
            {
                let d = (x as f32 + 0.5 - p.x).hypot(y as f32 + 0.5 - p.y);
                let coverage =
                    (0.5 + stroke * 0.5 - (d - radius + stroke * 0.5).abs()).clamp(0.0, 1.0);
                if coverage > 0.0 {
                    blend(
                        &mut self.pixels()[(y * width + x) as usize],
                        color,
                        coverage,
                    );
                }
            }
        }
    }
    pub fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }
    pub fn read_native_icon(handle: HICON) -> Result<Icon> {
        let mut surface = Self::new(64, 64)?;
        surface.clear();
        // SAFETY: handle is borrowed from a live owned Shell icon; drawing is synchronous.
        unsafe {
            DrawIconEx(surface.dc, 0, 0, handle, 64, 64, 0, None, DI_NORMAL)?;
            let _ = GdiFlush();
        }
        let mut pixels = surface.pixels().to_vec();
        if pixels.iter().all(|pixel| pixel >> 24 == 0) {
            // Legacy mask icons have no alpha channel. A second draw over white recovers
            // their coverage without turning the transparent area into an opaque rectangle.
            let mut white = Self::new(64, 64)?;
            white.pixels().fill(0xffffffff);
            unsafe {
                DrawIconEx(white.dc, 0, 0, handle, 64, 64, 0, None, DI_NORMAL)?;
                let _ = GdiFlush();
            }
            for (black, white) in pixels.iter_mut().zip(white.pixels()) {
                let difference =
                    |shift: u32| ((*white >> shift) & 255).saturating_sub((*black >> shift) & 255);
                let alpha = 255 - difference(0).max(difference(8)).max(difference(16));
                *black = (*black & 0x00ffffff) | alpha << 24;
            }
        }
        Ok(Icon {
            width: 64,
            height: 64,
            pixels,
        })
    }

    pub fn tray_icon() -> Result<HICON> {
        let mut image = Self::new(32, 32)?;
        image.actor(None);
        unsafe {
            let mask_bits = [0u8; 128];
            let mask = Bitmap {
                handle: CreateBitmap(32, 32, 1, 1, Some(mask_bits.as_ptr().cast())),
            };
            CreateIconIndirect(&ICONINFO {
                fIcon: true.into(),
                hbmMask: mask.handle,
                hbmColor: image._bitmap.handle,
                ..Default::default()
            })
        }
    }
    fn image(&mut self, image: &Icon, at: Point, size: Point) {
        let (width, height) = (self.width, self.height);
        let pixels = self.pixels();
        for y in (at.y.floor() as i32).max(0)..((at.y + size.y).ceil() as i32).min(height) {
            for x in (at.x.floor() as i32).max(0)..((at.x + size.x).ceil() as i32).min(width) {
                let u = (((x as f32 + 0.5 - at.x) / size.x) * image.width as f32)
                    .clamp(0.0, image.width as f32 - 1.0) as usize;
                let v = (((y as f32 + 0.5 - at.y) / size.y) * image.height as f32)
                    .clamp(0.0, image.height as f32 - 1.0) as usize;
                blend(
                    &mut pixels[(y * width + x) as usize],
                    image.pixels[v * image.width + u],
                    1.0,
                );
            }
        }
    }

    fn sprite(&mut self, image: &Icon, center: Point, size: Point, angle: f32, opacity: f32) {
        if size.x <= 0.0 || size.y <= 0.0 {
            return;
        }
        let (sin, cos) = angle.sin_cos();
        let rx = (size.x * cos.abs() + size.y * sin.abs()) * 0.5;
        let ry = (size.x * sin.abs() + size.y * cos.abs()) * 0.5;
        let (width, height) = (self.width, self.height);
        let pixels = self.pixels();
        // Inverse sample the borrowed source directly: no rotated bitmap allocations.
        for y in
            ((center.y - ry).floor() as i32).max(0)..((center.y + ry).ceil() as i32).min(height)
        {
            for x in
                ((center.x - rx).floor() as i32).max(0)..((center.x + rx).ceil() as i32).min(width)
            {
                let dx = x as f32 + 0.5 - center.x;
                let dy = y as f32 + 0.5 - center.y;
                let u = (dx * cos + dy * sin) / size.x + 0.5;
                let v = (-dx * sin + dy * cos) / size.y + 0.5;
                if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) {
                    let sx = (u * image.width as f32) as usize;
                    let sy = (v * image.height as f32) as usize;
                    blend(
                        &mut pixels[(y * width + x) as usize],
                        image.pixels[sy * image.width + sx],
                        opacity.clamp(0.0, 1.0),
                    );
                }
            }
        }
    }

    pub fn actor(&mut self, icon: Option<&Icon>) {
        self.clear();
        let size = self.width;
        if let Some(icon) = icon {
            let factor = (size - 2) as f32 / icon.width.max(icon.height) as f32;
            let width = (icon.width as f32 * factor).round() as i32;
            let height = (icon.height as f32 * factor).round() as i32;
            let left = (size - width) / 2;
            let top = (size - height) / 2;
            let pixels = self.pixels();
            for y in 0..height {
                for x in 0..width {
                    pixels[((y + top) * size + left + x) as usize] =
                        icon.pixels[(y as usize * icon.height / height as usize) * icon.width
                            + x as usize * icon.width / width as usize];
                }
            }
        } else {
            self.circle(
                size as f32 / 2.0,
                size as f32 / 2.0,
                size as f32 / 2.0 - 1.0,
                0xffe98a3b,
            );
        }
    }

    pub fn scene(&mut self, primitives: &[Primitive], scale: f32, offset: Point) {
        self.clear();
        let map = |p: Point| Point::new(p.x * scale - offset.x, p.y * scale - offset.y);
        for primitive in primitives {
            match primitive {
                Primitive::Circle {
                    center,
                    radius,
                    color,
                    width,
                } => self.ring(map(*center), radius * scale, *color, width * scale),
                Primitive::Line {
                    from,
                    to,
                    color,
                    width,
                } => {
                    let a = map(*from);
                    let b = map(*to);
                    let n = a.distance(b).ceil().max(1.0) as usize;
                    for i in 0..=n {
                        let t = i as f32 / n as f32;
                        self.circle(
                            a.x + (b.x - a.x) * t,
                            a.y + (b.y - a.y) * t,
                            width * scale * 0.5,
                            *color,
                        );
                    }
                }
                Primitive::Image { at, size, image } => {
                    self.image(image, map(*at), Point::new(size.x * scale, size.y * scale))
                }
                Primitive::Sprite {
                    center,
                    size,
                    angle,
                    opacity,
                    image,
                } => {
                    self.sprite(
                        image,
                        map(*center),
                        Point::new(size.x * scale, size.y * scale),
                        *angle,
                        *opacity,
                    );
                }
                Primitive::Text { at, text, size } => {
                    let at = map(*at);
                    // SAFETY: the font is restored/deleted before returning; the DC owns its DIB.
                    unsafe {
                        let font = CreateFontW(
                            -(*size * scale).round() as i32,
                            0,
                            0,
                            0,
                            600,
                            0,
                            0,
                            0,
                            DEFAULT_CHARSET,
                            OUT_DEFAULT_PRECIS,
                            CLIP_DEFAULT_PRECIS,
                            ANTIALIASED_QUALITY,
                            0,
                            font_face(),
                        );
                        let old = SelectObject(self.dc, font.into());
                        SetBkMode(self.dc, TRANSPARENT);
                        SetTextColor(self.dc, COLORREF(0x00ffffff));
                        let mut bounds = RECT {
                            left: at.x as i32,
                            top: at.y as i32,
                            right: self.width,
                            bottom: self.height,
                        };
                        let mut chars: Vec<_> = text.encode_utf16().collect();
                        DrawTextW(self.dc, &mut chars, &mut bounds, DT_WORDBREAK | DT_NOPREFIX);
                        SelectObject(self.dc, old);
                        let _ = DeleteObject(font.into());
                        let _ = GdiFlush();
                    }
                }
            }
        }
        if !primitives
            .iter()
            .any(|p| matches!(p, Primitive::Text { .. }))
        {
            return;
        }
        // GDI writes RGB but no alpha for text. Convert its antialiased white mask to BGRA.
        for pixel in self.pixels() {
            if *pixel >> 24 == 0 {
                let alpha = (*pixel & 255)
                    .max((*pixel >> 8) & 255)
                    .max((*pixel >> 16) & 255);
                *pixel |= alpha << 24;
            }
        }
    }

    pub fn dots(&mut self, dots: &[Dot], scale: f32, left: i32, top: i32) {
        self.clear();
        self.overlay_dots(dots, scale, left, top);
    }
    pub fn overlay_dots(&mut self, dots: &[Dot], scale: f32, left: i32, top: i32) {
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
        let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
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
        file.flush()
    }
}

fn blend(destination: &mut u32, color: u32, coverage: f32) {
    let channel = |shift: u32| (((color >> shift) & 255) as f32 * coverage).round() as u32;
    let alpha = channel(24);
    let inverse = 255 - alpha;
    let composite =
        |shift: u32| (channel(shift) + ((*destination >> shift) & 255) * inverse / 255).min(255);
    *destination = composite(24) << 24 | composite(16) << 16 | composite(8) << 8 | composite(0);
}

#[cfg(test)]
mod transformed_sprite_tests {
    use super::*;
    #[test]
    fn chinese_text_is_measured_and_long_hints_wrap() {
        super::super::locale::apply(crate::shared::language::LanguageChoice::Chinese);
        let short = text_extent("准备好了", 14.0, 400.0);
        assert!(short.x > 20.0 && short.x < "准备好了".len() as f32 * 14.0);
        let multiline = text_extent(
            "按住往右滑，松手出发；\n按住前面的小标记来回摩擦，可以加速",
            14.0,
            200.0,
        );
        assert!(multiline.y > short.y * 1.5);
        assert!(multiline.x <= 201.0);
    }
    #[test]
    fn rotated_bounds_and_premultiplied_fade() {
        let icon = std::sync::Arc::new(Icon {
            width: 2,
            height: 1,
            pixels: vec![0xffff0000, 0xff00ff00],
        });
        let primitive = Primitive::Sprite {
            center: Point::new(10.0, 10.0),
            size: Point::new(8.0, 4.0),
            angle: std::f32::consts::FRAC_PI_2,
            opacity: 0.5,
            image: icon,
        };
        let (min, max) = primitive.bounds(|_, _| Point::default());
        assert!((min.x - 8.0).abs() < 0.001 && (min.y - 6.0).abs() < 0.001);
        assert!((max.x - 12.0).abs() < 0.001 && (max.y - 14.0).abs() < 0.001);
        let mut surface = Surface::new(20, 20).unwrap();
        surface.scene(&[primitive], 1.0, Point::default());
        let pixels = surface.pixels();
        assert_eq!(pixels.iter().filter(|&&p| p != 0).count(), 32);
        assert!(pixels.iter().filter(|&&p| p != 0).all(|&p| p >> 24 == 128));
        assert_eq!(pixels[7 * 20 + 9], 0x80800000);
        assert_eq!(pixels[12 * 20 + 9], 0x80008000);
        assert_eq!(pixels[5 * 20 + 9], 0);
    }
}
