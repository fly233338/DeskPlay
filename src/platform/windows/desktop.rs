use super::renderer::{Bitmap, bitmap_info};
use crate::shared::Icon;
use windows::{
    Win32::{
        Foundation::SIZE,
        Graphics::Gdi::*,
        System::{Com::*, SystemServices::*, Variant::VARIANT},
        UI::Shell::*,
    },
    core::{Interface, Result},
};

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}
struct ItemId(*mut Common::ITEMIDLIST);
impl Drop for ItemId {
    fn drop(&mut self) {
        unsafe {
            CoTaskMemFree(Some(self.0.cast()));
        }
    }
}

/// Explicit Play action only: ask Explorer to show the desktop, without injecting keys.
pub fn show_desktop() -> Result<()> {
    // SAFETY: interfaces stay on the calling UI thread and drop before its COM apartment.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _apartment = Apartment;
        let shell: IShellDispatch = CoCreateInstance(&Shell, None, CLSCTX_INPROC_SERVER)?;
        shell.MinimizeAll()
    }
}

pub fn load_icons() -> Result<Vec<Icon>> {
    // SAFETY: this function runs on a dedicated worker. COM objects never leave that thread;
    // the apartment outlives all interfaces and returned data consists only of owned pixels.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _apartment = Apartment;
        let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
        let empty = VARIANT::default();
        let mut desktop = 0;
        let dispatch =
            shell.FindWindowSW(&empty, &empty, SWC_DESKTOP, &mut desktop, SWFO_NEEDDISPATCH)?;
        let provider: IServiceProvider = dispatch.cast()?;
        let browser: IShellBrowser = provider.QueryService(&SID_STopLevelBrowser)?;
        let view: IFolderView2 = browser.QueryActiveShellView()?.cast()?;
        if view.GetCurrentFolderFlags()? & FWF_NOICONS.0 as u32 != 0 {
            return Ok(Vec::new());
        }
        let folder: IShellFolder = view.GetFolder()?;
        let count = view.ItemCount(SVGIO_ALLVIEW)?.min(128);
        let mut icons = Vec::with_capacity(8);
        for index in 0..count {
            let Ok(raw) = view.Item(index) else {
                continue;
            };
            let id = ItemId(raw);
            // Reading positions also verifies that the item belongs to the actual desktop view.
            if view.GetItemPosition(id.0).is_err() {
                continue;
            }
            let Ok(item) = SHCreateItemWithParent::<_, IShellItem>(None, &folder, id.0) else {
                continue;
            };
            let Ok(attrs) =
                item.GetAttributes(SFGAO_LINK | SFGAO_HIDDEN | SFGAO_SYSTEM | SFGAO_FOLDER)
            else {
                continue;
            };
            if attrs.0 & (SFGAO_HIDDEN | SFGAO_SYSTEM | SFGAO_FOLDER).0 != 0 {
                continue;
            }
            if attrs.0 & SFGAO_LINK.0 == 0 {
                continue;
            }
            let Ok(factory) = item.cast::<IShellItemImageFactory>() else {
                continue;
            };
            // Memory/cache only: never resolve link targets, generate thumbnails, or hydrate files.
            let Ok(handle) = factory.GetImage(
                SIZE { cx: 64, cy: 64 },
                SIIGBF_ICONONLY | SIIGBF_INCACHEONLY | SIIGBF_MEMORYONLY,
            ) else {
                continue;
            };
            let bitmap = Bitmap { handle };
            if let Some(icon) = copy_pixels(&bitmap) {
                icons.push(icon);
            }
            if icons.len() == 8 {
                break;
            }
        }
        Ok(icons)
    }
}

fn copy_pixels(bitmap: &Bitmap) -> Option<Icon> {
    // SAFETY: bitmap is owned and not selected into a DC; GetDIBits writes at most the
    // validated dimensions into a correctly sized buffer. No native resource escapes.
    unsafe {
        let mut object = BITMAP::default();
        if GetObjectW(
            bitmap.handle.into(),
            std::mem::size_of::<BITMAP>() as i32,
            Some((&mut object as *mut BITMAP).cast()),
        ) == 0
        {
            return None;
        }
        let (width, height) = (object.bmWidth, object.bmHeight.abs());
        if width <= 0 || height <= 0 || width > 256 || height > 256 {
            return None;
        }
        let mut pixels = vec![0u32; (width * height) as usize];
        let mut info = bitmap_info(width, height);
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            return None;
        }
        let copied = GetDIBits(
            dc,
            bitmap.handle,
            0,
            height as u32,
            Some(pixels.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        if copied != height {
            return None;
        }
        // Some legacy Shell icons have no alpha channel; keep their image visible.
        if pixels.iter().all(|p| p >> 24 == 0) {
            for p in &mut pixels {
                *p |= 0xff000000;
            }
        }
        Some(Icon {
            width: width as usize,
            height: height as usize,
            pixels,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Read-only Shell probe on the current Windows desktop"]
    fn shell_cache_probe() {
        match load_icons() {
            Ok(icons) => {
                assert!(icons.len() <= 8);
                println!("Shell cache probe succeeded: {} icons", icons.len());
            }
            Err(error) => panic!("Shell cache probe failed: {error}"),
        }
    }
}
