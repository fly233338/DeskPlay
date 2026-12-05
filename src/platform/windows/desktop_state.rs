use super::{files, instance::Handle};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, Threading::*, Variant::VARIANT},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::{Interface, Result, w},
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Identity {
    window: usize,
    pid: u32,
    created: u64,
}
impl Identity {
    fn read(window: HWND) -> Result<Self> {
        // SAFETY: query-only process handle is owned until GetProcessTimes completes.
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(window, Some(&mut pid));
            let process = Handle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)?);
            let (mut created, mut exited, mut kernel, mut user) = Default::default();
            GetProcessTimes(process.0, &mut created, &mut exited, &mut kernel, &mut user)?;
            Ok(Self {
                window: window.0 as usize,
                pid,
                created: ((created.dwHighDateTime as u64) << 32) | created.dwLowDateTime as u64,
            })
        }
    }
    fn hwnd(self) -> HWND {
        HWND(self.window as *mut _)
    }
}
#[derive(Clone, Copy)]
struct Snapshot {
    identity: Identity,
    visible: bool,
    hidden_preference: bool,
}
impl Snapshot {
    fn current() -> Result<Self> {
        // SAFETY: all Shell interfaces stay within this thread's scoped COM apartment.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let _apartment = super::desktop::Apartment;
            let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
            let empty = VARIANT::default();
            let mut id = 0;
            let dispatch =
                shell.FindWindowSW(&empty, &empty, SWC_DESKTOP, &mut id, SWFO_NEEDDISPATCH)?;
            let provider: IServiceProvider = dispatch.cast()?;
            let browser: IShellBrowser = provider.QueryService(&SID_STopLevelBrowser)?;
            let view = browser.QueryActiveShellView()?;
            let folder: IFolderView2 = view.cast()?;
            let preference = folder.GetCurrentFolderFlags()? & FWF_NOICONS.0 as u32 != 0;
            let window = FindWindowExW(Some(view.GetWindow()?), None, w!("SysListView32"), None)?;
            Self::read(window, preference)
        }
    }
    fn read(window: HWND, hidden_preference: bool) -> Result<Self> {
        Ok(Self {
            identity: Identity::read(window)?,
            visible: unsafe { IsWindowVisible(window) }.as_bool(),
            hidden_preference,
        })
    }
}
#[derive(Clone, Copy)]
struct Record {
    identity: Identity,
}
impl Record {
    fn encode(self) -> String {
        format!(
            "{} {} {} true\n",
            self.identity.window, self.identity.pid, self.identity.created
        )
    }
    fn parse(text: &str) -> Option<Self> {
        let mut fields = text.split_whitespace();
        let identity = Identity {
            window: fields.next()?.parse().ok()?,
            pid: fields.next()?.parse().ok()?,
            created: fields.next()?.parse().ok()?,
        };
        (fields.next() == Some("true") && fields.next().is_none()).then_some(Self { identity })
    }
    fn should_restore(self, current: Snapshot) -> bool {
        self.identity == current.identity && !current.hidden_preference && !current.visible
    }
}
fn io_error(error: io::Error) -> windows::core::Error {
    windows::core::Error::new(E_FAIL, error.to_string())
}
fn clear(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_error(e)),
    }
}
fn restore(path: &Path, record: Record, current: Snapshot) -> Result<()> {
    if record.should_restore(current) {
        // SAFETY: current Shell view and owning process creation time match the saved identity.
        unsafe {
            let _ = ShowWindow(current.identity.hwnd(), SW_SHOWNA);
        }
        if !unsafe { IsWindowVisible(current.identity.hwnd()) }.as_bool() {
            return Err(windows::core::Error::new(
                E_FAIL,
                "Desktop icons could not be restored",
            ));
        }
    }
    // A replaced Explorer/view or an explicit hide preference invalidates our old ownership.
    clear(path)
}
fn recover_at(path: &Path, current: impl FnOnce() -> Result<Snapshot>) -> Result<()> {
    let text = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io_error(e)),
    };
    let Some(record) = Record::parse(&text) else {
        return clear(path);
    };
    restore(path, record, current()?)
}

fn recovery_path() -> Result<PathBuf> {
    let mut session = 0;
    // SAFETY: this query writes one session ID for the current process.
    unsafe {
        windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(
            GetCurrentProcessId(),
            &mut session,
        )?;
    }
    // Match the Local\ mutex scope: separate Windows sessions must not share recovery ownership.
    files::data_file(&format!("desktop-recovery-{session}.ini")).map_err(io_error)
}

/// Durable ownership accompanies the temporary hide; no background recovery process is used.
pub struct DesktopVisibility {
    record: Option<Record>,
    path: PathBuf,
}
impl DesktopVisibility {
    pub fn recover() -> Result<()> {
        recover_at(&recovery_path()?, Snapshot::current)
    }
    pub fn acquire() -> Result<Self> {
        let path = recovery_path()?;
        recover_at(&path, Snapshot::current)?;
        Self::acquire_view(path, Snapshot::current()?)
    }
    fn acquire_view(path: PathBuf, current: Snapshot) -> Result<Self> {
        if !current.visible || current.hidden_preference {
            return Ok(Self { record: None, path });
        }
        let record = Record {
            identity: current.identity,
        };
        files::write_file(&path, record.encode().as_bytes()).map_err(io_error)?;
        let guard = Self {
            record: Some(record),
            path,
        };
        // SAFETY: hide only the captured Shell view after its original visibility is durable.
        unsafe {
            let _ = ShowWindow(current.identity.hwnd(), SW_HIDE);
        }
        if unsafe { IsWindowVisible(current.identity.hwnd()) }.as_bool() {
            return Err(windows::core::Error::new(
                E_FAIL,
                "Desktop icons could not be hidden",
            ));
        }
        Ok(guard)
    }
}
impl Drop for DesktopVisibility {
    fn drop(&mut self) {
        if let Some(record) = self.record
            && let Ok(current) = Snapshot::current()
        {
            let _ = restore(&self.path, record, current);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery_requires_same_view_and_visible_original() {
        let record = Record {
            identity: Identity {
                window: 1,
                pid: 2,
                created: 3,
            },
        };
        assert!(Record::parse(&record.encode()).is_some());
        assert!(Record::parse("1 2 3 false").is_none());
        let current = Snapshot {
            identity: record.identity,
            visible: false,
            hidden_preference: false,
        };
        assert!(record.should_restore(current));
        assert!(!record.should_restore(Snapshot {
            hidden_preference: true,
            ..current
        }));
        assert!(!record.should_restore(Snapshot {
            visible: true,
            ..current
        }));
        for identity in [
            Identity {
                window: 4,
                ..current.identity
            },
            Identity {
                pid: 4,
                ..current.identity
            },
            Identity {
                created: 4,
                ..current.identity
            },
        ] {
            assert!(!record.should_restore(Snapshot {
                identity,
                ..current
            }));
        }
    }
    #[test]
    #[ignore = "Briefly hides/restores the actual desktop view using a separate test record"]
    fn desktop_visibility_restores() {
        let current = Snapshot::current().unwrap();
        let path = std::env::temp_dir().join(format!("deskplay-view-{}.ini", std::process::id()));
        let guard = DesktopVisibility::acquire_view(path.clone(), current).unwrap();
        drop(guard);
        assert_eq!(Snapshot::current().unwrap().visible, current.visible);
        assert!(!path.exists());
    }
    #[test]
    #[ignore = "Subprocess entry used by the supervised crash recovery test"]
    fn recovery_child() {
        let Some(path) = std::env::var_os("DESKPLAY_TEST_RECORD") else {
            return;
        };
        let path = PathBuf::from(path);
        let name = std::env::var("DESKPLAY_TEST_INSTANCE").unwrap();
        let Some(_instance) = super::super::instance::Instance::named(&name).unwrap() else {
            panic!("duplicate instance")
        };
        let hwnd = HWND(
            std::env::var("DESKPLAY_TEST_VIEW")
                .unwrap()
                .parse::<usize>()
                .unwrap() as *mut _,
        );
        if std::env::var("DESKPLAY_TEST_MODE").unwrap() == "hide" {
            let _guard =
                DesktopVisibility::acquire_view(path.clone(), Snapshot::read(hwnd, false).unwrap())
                    .unwrap();
            fs::write(path.with_extension("ready"), b"ready").unwrap();
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        } else {
            recover_at(&path, || Snapshot::read(hwnd, false)).unwrap();
        }
    }
    #[test]
    #[ignore = "Supervised child-process termination; uses only an owned offscreen view"]
    fn crash_recovery_and_single_instance() {
        use std::{
            process::{Child, Command, Stdio},
            time::{Duration, Instant},
        };
        // The parent owns the view and restores it even when a child assertion fails.
        let window = super::super::Window(
            unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("STATIC"),
                    w!("DeskPlay recovery test"),
                    WS_POPUP,
                    -32000,
                    -32000,
                    40,
                    40,
                    None,
                    None,
                    None,
                    None,
                )
            }
            .unwrap(),
        );
        unsafe {
            let _ = ShowWindow(window.0, SW_SHOWNOACTIVATE);
        }
        let dir = std::env::temp_dir().join(format!("deskplay-recovery-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("view.ini");
        struct Supervisor {
            child: Option<Child>,
            window: HWND,
            path: PathBuf,
            dir: PathBuf,
        }
        impl Drop for Supervisor {
            fn drop(&mut self) {
                if let Some(child) = &mut self.child {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                unsafe {
                    let _ = ShowWindow(self.window, SW_SHOWNA);
                }
                let _ = fs::remove_file(&self.path);
                let _ = fs::remove_file(self.path.with_extension("ready"));
                let _ = fs::remove_file(self.dir.join("blocked"));
                let _ = fs::remove_dir(&self.dir);
            }
        }
        let mut supervisor = Supervisor {
            child: None,
            window: window.0,
            path: path.clone(),
            dir: dir.clone(),
        };
        let current = Snapshot::read(window.0, false).unwrap();
        fs::write(dir.join("blocked"), b"file").unwrap();
        assert!(DesktopVisibility::acquire_view(dir.join("blocked/view.ini"), current).is_err());
        assert!(unsafe { IsWindowVisible(window.0) }.as_bool());
        unsafe {
            let _ = ShowWindow(window.0, SW_HIDE);
        }
        let already_hidden =
            DesktopVisibility::acquire_view(path.clone(), Snapshot::read(window.0, false).unwrap())
                .unwrap();
        drop(already_hidden);
        assert!(!path.exists());
        for snapshot in [
            Snapshot {
                hidden_preference: true,
                ..current
            },
            Snapshot {
                identity: Identity {
                    created: current.identity.created + 1,
                    ..current.identity
                },
                ..current
            },
        ] {
            files::write_file(
                &path,
                Record {
                    identity: current.identity,
                }
                .encode()
                .as_bytes(),
            )
            .unwrap();
            recover_at(&path, || {
                Ok(Snapshot {
                    visible: false,
                    ..snapshot
                })
            })
            .unwrap();
            assert!(!path.exists());
            assert!(!unsafe { IsWindowVisible(window.0) }.as_bool());
        }
        unsafe {
            let _ = ShowWindow(window.0, SW_SHOWNA);
        }
        let name = format!("Local\\DeskPlay.Test.{}", std::process::id());
        let spawn = |mode: &str| {
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "platform::windows::desktop_state::tests::recovery_child",
                    "--ignored",
                    "--nocapture",
                ])
                .env("DESKPLAY_TEST_RECORD", &path)
                .env("DESKPLAY_TEST_INSTANCE", &name)
                .env("DESKPLAY_TEST_VIEW", (window.0.0 as usize).to_string())
                .env("DESKPLAY_TEST_MODE", mode)
                .stdout(Stdio::null())
                .spawn()
                .unwrap()
        };
        let pump = || unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        };
        supervisor.child = Some(spawn("hide"));
        let deadline = Instant::now() + Duration::from_secs(10);
        while !path.with_extension("ready").exists() && Instant::now() < deadline {
            pump();
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            path.with_extension("ready").exists(),
            "child did not hide view"
        );
        assert!(!unsafe { IsWindowVisible(window.0) }.as_bool());
        assert!(
            super::super::instance::Instance::named(&name)
                .unwrap()
                .is_none()
        );
        let mut child = supervisor.child.take().unwrap();
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(path.exists());
        assert!(
            super::super::instance::Instance::named(&name)
                .unwrap()
                .is_some()
        );
        supervisor.child = Some(spawn("recover"));
        let deadline = Instant::now() + Duration::from_secs(10);
        let status = loop {
            pump();
            if let Some(status) = supervisor.child.as_mut().unwrap().try_wait().unwrap() {
                break status;
            }
            assert!(Instant::now() < deadline, "recovery child timed out");
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(status.success());
        assert!(unsafe { IsWindowVisible(window.0) }.as_bool());
        assert!(!path.exists());
        println!(
            "Child termination retained recovery record; restart restored owned view; singleton released after termination"
        );
    }
}
