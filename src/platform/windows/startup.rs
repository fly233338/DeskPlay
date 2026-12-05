use super::*;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const START_TIMER: usize = 2;

impl Platform {
    #[cfg(test)]
    pub(crate) fn start_timer_running(&self) -> bool {
        self.start_timer
    }
    pub fn start_polling(&mut self) -> Result<()> {
        if self.start_timer {
            return Ok(());
        }
        // SAFETY: the control window belongs to this UI thread; timer 2 is startup-only.
        unsafe {
            if SetTimer(Some(self.control.0), START_TIMER, 100, None) == 0 {
                return Err(windows::core::Error::from_thread());
            }
        }
        self.start_timer = true;
        Ok(())
    }
    pub fn stop_start(&mut self) {
        unsafe {
            let _ = KillTimer(Some(self.control.0), START_TIMER);
        }
        self.start_timer = false;
        EVENTS.with_borrow_mut(|queue| queue.retain(|e| !matches!(e, NativeEvent::StartPoll)));
    }
    pub fn show_start_failure(&self, reason: Text) {
        // Do not steal focus back if the user deliberately switched applications.
        unsafe {
            let _ = ShowWindow(self.control.0, SW_SHOWNOACTIVATE);
        }
        self.status(reason);
    }
    pub fn input_stamp(&self) -> u32 {
        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: only a timestamp is read; no keyboard or pointer contents are captured.
        unsafe {
            let _ = GetLastInputInfo(&mut info);
        }
        info.dwTime
    }
    pub fn start_cancel_pressed(&self) -> bool {
        // Checked only while an explicit start is pending; never installs a hook.
        unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) < 0 }
    }
    pub fn game_pointer_captured(&self) -> bool {
        unsafe { GetCapture() == self.actor.0 }
    }
    pub fn startup_diagnostic(
        &self,
        stage: &str,
        elapsed: Duration,
        error: Option<i32>,
        icons: usize,
    ) {
        let foreground = unsafe { GetForegroundWindow() };
        let mut name = [0u16; 128];
        let length = unsafe { GetClassNameW(foreground, &mut name) }.max(0) as usize;
        let class = String::from_utf16_lossy(&name[..length]);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let code = error.map_or_else(|| "none".into(), |v| format!("0x{:08X}", v as u32));
        let icon_error = self
            .icon_error
            .map_or_else(|| "none".into(), |v| format!("0x{:08X}", v as u32));
        let text = format!(
            "timestamp_unix={stamp}\nstage={stage}\nelapsed_ms={}\nwindows={}\ndpi={}\nhresult={code}\nforeground_class={class}\ndesktop_foreground={}\nicon_loading={}\nicon_hresult={icon_error}\nlast_icon_count={}\nactive_icon_count={icons}\n",
            elapsed.as_millis(),
            windows_version(),
            self.area.scale * 96.0,
            self.desktop_is_foreground(),
            self.icon_loading,
            self.icon_count
        );
        // Best effort only; no file names, window titles or shell error messages enter this file.
        #[cfg(not(test))]
        let path = files::data_file("startup-diagnostics.txt");
        #[cfg(test)]
        let path: std::io::Result<std::path::PathBuf> =
            Ok("target/startup-diagnostics-test.txt".into());
        if let Ok(path) = path {
            let _ = files::write_file(&path, text.as_bytes());
        }
    }
}

fn windows_version() -> String {
    // RTL_OSVERSIONINFOW layout is fixed by Windows. RtlGetVersion reports the real
    // build independently of executable compatibility manifests. ntdll stays loaded.
    #[repr(C)]
    struct Version {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        service_pack: [u16; 128],
    }
    type Query = unsafe extern "system" fn(*mut Version) -> i32;
    unsafe {
        let Ok(module) = GetModuleHandleW(w!("ntdll.dll")) else {
            return "unavailable".into();
        };
        let Some(address) = GetProcAddress(module, windows::core::s!("RtlGetVersion")) else {
            return "unavailable".into();
        };
        let query: Query = std::mem::transmute(address);
        let mut version = Version {
            size: std::mem::size_of::<Version>() as u32,
            major: 0,
            minor: 0,
            build: 0,
            platform: 0,
            service_pack: [0; 128],
        };
        if query(&mut version) < 0 {
            return "unavailable".into();
        }
        format!("{}.{}.{}", version.major, version.minor, version.build)
    }
}
