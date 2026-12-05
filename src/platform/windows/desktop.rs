use super::renderer::{Bitmap, Surface, bitmap_info};
use crate::shared::Icon;
use windows::{
    Win32::{
        Foundation::SIZE,
        Graphics::Gdi::*,
        Storage::FileSystem::*,
        System::{Com::*, SystemServices::*, Variant::VARIANT},
        UI::{
            Shell::*,
            WindowsAndMessaging::{DestroyIcon, HICON},
        },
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

pub struct IconLoad {
    pub icons: Vec<Icon>,
    pub summary: String,
}

pub fn load_icons() -> Result<IconLoad> {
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
            return Ok(IconLoad {
                icons: Vec::new(),
                summary: "Desktop icons are hidden".into(),
            });
        }
        let folder: IShellFolder = view.GetFolder()?;
        let count = view.ItemCount(SVGIO_ALLVIEW)?.min(128);
        let mut icons = Vec::with_capacity(22);
        let mut order: Vec<i32> = (0..count).collect();
        let mut random = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        for i in (1..order.len()).rev() {
            random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
            order.swap(i, (random as usize) % (i + 1));
        }
        let (mut inspected, mut filtered, mut failed) = (0, 0, 0);
        let mut first_error = None;
        for index in order {
            inspected += 1;
            let result = (|| -> Result<Option<Icon>> {
                let id = ItemId(view.Item(index)?);
                let item: IShellItem = SHCreateItemWithParent(None, &folder, id.0)?;
                let attrs = item
                    .GetAttributes(SFGAO_HIDDEN | SFGAO_LINK | SFGAO_FILESYSTEM | SFGAO_ISSLOW)?;
                if attrs.0 & SFGAO_HIDDEN.0 != 0 {
                    return Ok(None);
                }
                let factory: IShellItemImageFactory = item.cast()?;
                let size = SIZE { cx: 64, cy: 64 };
                if may_extract_local(&item, attrs) {
                    return read_shell_icon(&item).map(Some);
                }
                let handle = factory.GetImage(
                    size,
                    SIIGBF_ICONONLY | SIIGBF_MEMORYONLY | SIIGBF_INCACHEONLY,
                )?;
                let bitmap = Bitmap { handle };
                copy_pixels(&bitmap).map(Some).ok_or_else(|| {
                    windows::core::Error::new(
                        windows::Win32::Foundation::E_FAIL,
                        "Could not copy Shell icon pixels",
                    )
                })
            })();
            match result {
                Ok(Some(icon)) => icons.push(icon),
                Ok(None) => filtered += 1,
                Err(error) => {
                    failed += 1;
                    first_error.get_or_insert_with(|| error.to_string());
                }
            }
            if icons.len() == 22 {
                break;
            }
        }
        let summary = format!(
            "view={count}, inspected={inspected}, filtered={filtered}, failed={failed}, loaded={}, first_error={}",
            icons.len(),
            first_error.as_deref().unwrap_or("none")
        );
        Ok(IconLoad { icons, summary })
    }
}

struct NativeIcon(HICON);
impl Drop for NativeIcon {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyIcon(self.0);
        }
    }
}

fn read_shell_icon(item: &IShellItem) -> Result<Icon> {
    // SHGetFileInfo uses the actual Shell item icon rather than a per-class image-factory placeholder.
    // SAFETY: the absolute PIDL remains owned through the call; the returned icon is separately owned.
    unsafe {
        let id = ItemId(SHGetIDListFromObject(item)?);
        let mut info = SHFILEINFOW::default();
        let result = SHGetFileInfoW(
            windows::core::PCWSTR(id.0.cast()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_PIDL | SHGFI_ICON | SHGFI_LARGEICON,
        );
        if result == 0 {
            return Err(windows::core::Error::from_thread());
        }
        let icon = NativeIcon(info.hIcon);
        Surface::read_native_icon(icon.0)
    }
}

fn local_file(path: &str) -> bool {
    if path.as_bytes().get(1) != Some(&b':') || path.as_bytes().get(2) != Some(&b'\\') {
        return false;
    }
    let root: Vec<u16> = path[..3].encode_utf16().chain(Some(0)).collect();
    let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
    unsafe {
        // DRIVE_FIXED = 3. Do not query metadata on UNC or mapped network drives.
        if GetDriveTypeW(windows::core::PCWSTR(root.as_ptr())) != 3 {
            return false;
        }
        let attrs = GetFileAttributesW(windows::core::PCWSTR(wide.as_ptr()));
        attrs != INVALID_FILE_ATTRIBUTES
            && attrs
                & (FILE_ATTRIBUTE_OFFLINE.0
                    | FILE_ATTRIBUTE_REPARSE_POINT.0
                    | FILE_ATTRIBUTE_RECALL_ON_OPEN.0
                    | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0)
                == 0
    }
}

fn may_extract_local(item: &IShellItem, attributes: SFGAO_FLAGS) -> bool {
    if attributes.0 & SFGAO_ISSLOW.0 != 0 {
        return false;
    }
    if attributes.0 & SFGAO_FILESYSTEM.0 == 0 {
        return true;
    }
    // Read metadata and, for a local .lnk, its stored target/icon paths. Never Resolve a link.
    unsafe {
        let Ok(path) = item.GetDisplayName(SIGDN_FILESYSPATH) else {
            return false;
        };
        let text = path.to_string().unwrap_or_default();
        CoTaskMemFree(Some(path.0.cast()));
        if !local_file(&text) {
            return false;
        }
        if attributes.0 & SFGAO_LINK.0 == 0 {
            return true;
        }
        if !text.to_ascii_lowercase().ends_with(".lnk") {
            return false;
        }
        let check = || -> Result<bool> {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let persist: IPersistFile = link.cast()?;
            let wide: Vec<_> = text.encode_utf16().chain(Some(0)).collect();
            persist.Load(windows::core::PCWSTR(wide.as_ptr()), STGM_READ)?;
            let mut target = [0u16; 1024];
            let mut icon = [0u16; 1024];
            let mut index = 0;
            link.GetPath(&mut target, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)?;
            link.GetIconLocation(&mut icon, &mut index)?;
            let string = |value: &[u16]| {
                String::from_utf16_lossy(
                    &value[..value.iter().position(|v| *v == 0).unwrap_or(value.len())],
                )
            };
            let target = string(&target);
            let icon = string(&icon);
            Ok(local_file(&target) && (icon.is_empty() || local_file(&icon)))
        };
        check().unwrap_or(false)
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

/// Owns only the temporary visibility change, never Explorer's persisted folder flags.
pub struct DesktopVisibility {
    window: windows::Win32::Foundation::HWND,
    restore: bool,
}
impl DesktopVisibility {
    pub fn acquire() -> Result<Self> {
        use windows::Win32::UI::WindowsAndMessaging::*;
        // SAFETY: COM interfaces remain in this apartment; the borrowed Explorer HWND is not destroyed.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let _apartment = Apartment;
            let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
            let empty = VARIANT::default();
            let mut id = 0;
            let dispatch =
                shell.FindWindowSW(&empty, &empty, SWC_DESKTOP, &mut id, SWFO_NEEDDISPATCH)?;
            let provider: IServiceProvider = dispatch.cast()?;
            let browser: IShellBrowser = provider.QueryService(&SID_STopLevelBrowser)?;
            let view = browser.QueryActiveShellView()?;
            let parent = view.GetWindow()?;
            let window =
                FindWindowExW(Some(parent), None, windows::core::w!("SysListView32"), None)?;
            let restore = IsWindowVisible(window).as_bool();
            let guard = Self { window, restore };
            if restore {
                let _ = ShowWindow(window, SW_HIDE);
            }
            if IsWindowVisible(window).as_bool() {
                return Err(windows::core::Error::new(
                    windows::Win32::Foundation::E_FAIL,
                    "Could not hide desktop icons",
                ));
            }
            Ok(guard)
        }
    }
}
impl Drop for DesktopVisibility {
    fn drop(&mut self) {
        use windows::Win32::UI::WindowsAndMessaging::*;
        // SAFETY: restore only the view this guard hid; Explorer may have destroyed it meanwhile.
        unsafe {
            if self.restore && IsWindow(Some(self.window)).as_bool() {
                let _ = ShowWindow(self.window, SW_SHOWNA);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extraction_requires_a_local_absolute_file() {
        assert!(!local_file(r"\\server\share\icon.ico"));
        assert!(!local_file("https://example.invalid/icon.ico"));
        assert!(!local_file("C:相对路径"));
        assert!(local_file(
            &std::env::current_dir()
                .unwrap()
                .join("Cargo.toml")
                .to_string_lossy()
        ));
    }

    #[test]
    #[ignore = "Read-only Shell probe on the current Windows desktop"]
    fn shell_cache_probe() {
        match load_icons() {
            Ok(result) => {
                assert!(result.icons.len() <= 22);
                println!("Shell icon probe: {}", result.summary);
                for (index, icon) in result.icons.iter().enumerate() {
                    assert!(
                        icon.pixels.iter().any(|pixel| pixel >> 24 != 0),
                        "Shell icon must be visible in a layered window"
                    );
                    let mut surface = super::super::renderer::Surface::new(96, 96).unwrap();
                    surface.actor(Some(icon));
                    surface
                        .save_bmp(&format!("target/desktop-icon-{index}.bmp"))
                        .unwrap();
                }
            }
            Err(error) => panic!("Shell cache probe failed: {error}"),
        }
    }
}

#[cfg(test)]
mod visibility_tests {
    use super::*;
    #[test]
    #[ignore = "Briefly hides and restores the real desktop icon view"]
    fn desktop_visibility_restores() {
        use windows::Win32::UI::WindowsAndMessaging::*;
        let guard = DesktopVisibility::acquire().unwrap();
        let hwnd = guard.window;
        let original = guard.restore;
        assert!(!unsafe { IsWindowVisible(hwnd) }.as_bool());
        drop(guard);
        assert_eq!(unsafe { IsWindowVisible(hwnd) }.as_bool(), original);
    }
}
