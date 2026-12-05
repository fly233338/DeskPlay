use super::*;
use crate::shared::language::Language;
use std::time::{Duration, Instant};
use windows::Win32::System::{ProcessStatus::*, Threading::*};

fn cpu_seconds() -> f64 {
    unsafe {
        let (mut created, mut exited, mut kernel, mut user) = Default::default();
        GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exited,
            &mut kernel,
            &mut user,
        )
        .unwrap();
        let ticks = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
        (ticks(kernel) + ticks(user)) as f64 / 10_000_000.0
    }
}

fn pump() {
    unsafe {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[test]
#[ignore = "Creates temporary native windows; run explicitly on an unlocked Windows desktop"]
fn native_lifecycle_and_measurements() {
    // Tests only our HWNDs, with no injected user input or changes to other applications.
    let mut platform = Platform::create(false).unwrap();
    let (width, height) = platform.dimensions();
    let position = Point::new(width * 0.75, height * 0.7);
    let dots = [Dot {
        center: Point::new(position.x - 100.0, position.y - 100.0),
        radius: 3.0,
        color: 0xffffffff,
    }];
    println!(
        "Work area: {}x{} pixels; DPI: {}",
        platform.area.rect.right - platform.area.rect.left,
        platform.area.rect.bottom - platform.area.rect.top,
        platform.area.scale * 96.0
    );
    // Keep stress-test windows outside the visible desktop; no rapid onscreen flashing.
    let pixel_width = platform.area.rect.right - platform.area.rect.left;
    let pixel_height = platform.area.rect.bottom - platform.area.rect.top;
    platform.area.rect = RECT {
        left: -32000,
        top: -32000,
        right: -32000 + pixel_width,
        bottom: -32000 + pixel_height,
    };
    let scene = [Primitive::Text {
        at: Point::new(100., 50.),
        text: "2".into(),
        size: 26.,
    }];
    platform.set_scene(&scene).unwrap();
    platform.draw(position, 24.0, &[]).unwrap();
    unsafe {
        assert!(IsWindowVisible(platform.scenery.0).as_bool());
        assert_ne!(
            GetWindowLongPtrW(platform.scenery.0, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0,
            0
        );
        assert!(IsWindowVisible(platform.actor.0).as_bool());
        let style = GetWindowLongPtrW(platform.actor.0, GWL_EXSTYLE) as u32;
        assert_ne!(style & WS_EX_TOOLWINDOW.0, 0);
        assert_eq!(style & (WS_EX_TOPMOST | WS_EX_APPWINDOW).0, 0);
        assert_ne!(
            GetWindowLongPtrW(platform.preview.0, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0,
            0
        );
    }
    // Empty and completely clipped scenes must also clear restore intent and cached pixels.
    for scene_to_clear in [
        vec![],
        vec![Primitive::Circle {
            center: Point::new(-100.0, -100.0),
            radius: 10.0,
            color: 0xffffffff,
            width: 0.0,
        }],
        vec![Primitive::Circle {
            center: Point::new(width + 100.0, height + 100.0),
            radius: 10.0,
            color: 0xffffffff,
            width: 0.0,
        }],
    ] {
        platform.set_scene(&scene_to_clear).unwrap();
        assert!(platform.scenery_surface.is_none());
        assert!(platform.layer_positions[2].is_none());
        platform.restore_layers().unwrap();
        assert!(!unsafe { IsWindowVisible(platform.scenery.0) }.as_bool());
        platform.set_scene(&scene).unwrap();
    }
    let idle_cpu = cpu_seconds();
    std::thread::sleep(Duration::from_secs(2));
    println!(
        "Static 2s CPU time (includes initial Shell worker): {:.6}s",
        cpu_seconds() - idle_cpu
    );
    assert!(!platform.timer);

    platform.capture();
    platform.draw(position, 24.0, &dots).unwrap();
    unsafe {
        assert_eq!(GetCapture(), platform.actor.0);
        assert!(IsWindowVisible(platform.preview.0).as_bool());
    }
    let began = Instant::now();
    platform.hide();
    println!(
        "Capture + preview hide API path: {:.3}ms",
        began.elapsed().as_secs_f64() * 1000.0
    );
    unsafe {
        assert!(GetCapture().is_invalid());
        assert!(!IsWindowVisible(platform.actor.0).as_bool());
        assert!(!IsWindowVisible(platform.scenery.0).as_bool());
        assert!(!IsWindowVisible(platform.preview.0).as_bool());
    }
    assert!(!platform.timer);
    pump();
    let mut icons = None;
    while let Some(event) = platform.pending_event() {
        if let Event::Icons(value) = event {
            icons = Some(value);
        }
    }
    platform.draw(position, 24.0, &[]).unwrap();
    platform.capture();
    unsafe {
        ReleaseCapture().unwrap();
    }
    assert!(
        std::iter::from_fn(|| platform.pending_event()).any(|event| matches!(event, Event::Cancel))
    );
    platform.animate(true).unwrap();
    unsafe {
        SendMessageW(
            platform.actor.0,
            WM_KEYDOWN,
            Some(WPARAM(VK_ESCAPE.0 as usize)),
            None,
        );
    }
    assert!(matches!(platform.pending_event(), Some(Event::Hide)));
    let began = Instant::now();
    platform.hide();
    println!(
        "Animating hide API path: {:.3}ms",
        began.elapsed().as_secs_f64() * 1000.0
    );
    assert!(!platform.timer);
    pump();
    while platform.pending_event().is_some() {}

    unsafe {
        let gdi = GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS);
        let user = GetGuiResources(GetCurrentProcess(), GR_USEROBJECTS);
        for _ in 0..100 {
            platform.set_scene(&scene).unwrap();
            platform.draw(position, 24.0, &dots).unwrap();
            platform.capture();
            platform.hide();
            pump();
            while platform.pending_event().is_some() {}
        }
        let final_gdi = GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS);
        let final_user = GetGuiResources(GetCurrentProcess(), GR_USEROBJECTS);
        assert!(
            final_gdi <= gdi,
            "GDI objects grew from {gdi} to {final_gdi}"
        );
        assert!(
            final_user <= user,
            "USER objects grew from {user} to {final_user}"
        );
        println!(
            "100 offscreen show/capture/hide cycles: GDI {gdi} -> {final_gdi}, USER {user} -> {final_user}"
        );
    }
    let began = Instant::now();
    let active_cpu = cpu_seconds();
    for i in 0..300 {
        platform
            .draw(
                Point::new(position.x - (i % 100) as f32, position.y - (i % 50) as f32),
                24.0,
                &[],
            )
            .unwrap();
    }
    println!(
        "300 unpaced sprite present calls: {:.3}ms wall, {:.6}s CPU (not FPS)",
        began.elapsed().as_secs_f64() * 1000.0,
        cpu_seconds() - active_cpu
    );
    platform.hide();
    pump();
    let idle_cpu = cpu_seconds();
    std::thread::sleep(Duration::from_secs(2));
    println!("Hidden 2s CPU time: {:.6}s", cpu_seconds() - idle_cpu);
    unsafe {
        let mut memory = PROCESS_MEMORY_COUNTERS {
            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            ..Default::default()
        };
        GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut memory,
            std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        )
        .unwrap();
        println!(
            "Native test process working set: {:.2} MiB",
            memory.WorkingSetSize as f64 / 1048576.0
        );
    }
    while let Some(event) = platform.pending_event() {
        if let Event::Icons(value) = event {
            icons = Some(value);
        }
    }
    if let Some(icons) = icons {
        assert!(icons.len() <= 22);
        println!("Background Shell sample: {} desktop icons", icons.len());
        platform.set_icon(icons.first());
        platform.draw(position, 24.0, &[]).unwrap();
        platform.hide();
    } else {
        println!("Shell worker did not finish during the measurement window");
    }
    // Registration is transactional: a persistence error releases the candidate,
    // and a conflicting replacement leaves the old registration and configuration intact.
    let candidate = Settings {
        shortcut: Shortcut {
            modifiers: 7,
            key: 134,
        },
        trajectory: false,
        ..Settings::default()
    };
    assert!(
        !platform.save_settings(candidate, || Err(std::io::Error::other(
            "test write failure"
        )))
    );
    assert!(platform._hotkey.is_none());
    assert!(platform.save_settings(candidate, || Ok(())));
    let reserved = Hotkey::register(
        platform.control.0,
        99,
        Shortcut {
            modifiers: 7,
            key: 135,
        },
    )
    .unwrap();
    let persisted = std::cell::Cell::new(false);
    assert!(!platform.save_settings(
        Settings {
            shortcut: reserved.shortcut,
            ..candidate
        },
        || {
            persisted.set(true);
            Ok(())
        }
    ));
    assert!(!persisted.get());
    assert_eq!(platform.configuration, candidate);
    assert_eq!(
        platform._hotkey.as_ref().unwrap().shortcut,
        candidate.shortcut
    );
    drop(reserved);
    // Reordering only our tool windows must not activate them.
    let cover = create_window(
        w!("DeskPlay test covering window"),
        WS_OVERLAPPEDWINDOW,
        WINDOW_EX_STYLE(0),
        RECT {
            left: -30000,
            top: -30000,
            right: -29900,
            bottom: -29900,
        },
    )
    .unwrap();
    unsafe {
        let _ = ShowWindow(cover.0, SW_SHOWNOACTIVATE);
    }
    let foreground = unsafe { GetForegroundWindow() };
    platform.sync_layers();
    assert_eq!(unsafe { GetForegroundWindow() }, foreground);
    for overlay in [platform.actor.0, platform.scenery.0, platform.preview.0] {
        let mut cursor = overlay;
        let mut covered = false;
        while let Ok(previous) = unsafe { GetWindow(cursor, GW_HWNDPREV) } {
            if previous.is_invalid() {
                break;
            }
            if previous == cover.0 {
                covered = true;
                break;
            }
            cursor = previous;
        }
        assert!(
            covered,
            "desktop overlays must remain below an ordinary application window"
        );
    }
    // Simulate Shell changes to our offscreen layers, without sending Win+D to the user's desktop.
    platform.set_scene(&scene).unwrap();
    platform.draw(position, 24.0, &[]).unwrap();
    pump();
    while platform.pending_event().is_some() {}
    let before = unsafe { GetForegroundWindow() };
    unsafe {
        let _ = ShowWindow(platform.actor.0, SW_SHOWMINNOACTIVE);
        let _ = ShowWindow(platform.scenery.0, SW_HIDE);
    }
    pump();
    let mut notified = false;
    while let Some(event) = platform.pending_event() {
        notified |= matches!(event, Event::Foreground);
    }
    assert!(notified);
    println!(
        "Before recovery: actor minimized={}, scenery visible={}",
        unsafe { IsIconic(platform.actor.0) }.as_bool(),
        unsafe { IsWindowVisible(platform.scenery.0) }.as_bool()
    );
    platform.restore_layers().unwrap();
    platform.sync_layers();
    assert!(!unsafe { IsIconic(platform.actor.0) }.as_bool());
    assert!(unsafe { IsWindowVisible(platform.actor.0) }.as_bool());
    assert!(unsafe { IsWindowVisible(platform.scenery.0) }.as_bool());
    assert_eq!(unsafe { GetForegroundWindow() }, before);
    platform.hide();
    pump();
    platform.restore_layers().unwrap();
    assert!(!unsafe { IsWindowVisible(platform.actor.0) }.as_bool());
    assert!(!unsafe { IsWindowVisible(platform.scenery.0) }.as_bool());
    drop(cover);
    let objects: Vec<_> = (0..22)
        .map(|i| Primitive::Circle {
            center: Point::new(
                100.0 + (i % 11) as f32 * 55.0,
                160.0 + (i / 11) as f32 * 55.0,
            ),
            radius: 20.0,
            color: 0xffd7d9dd,
            width: 0.0,
        })
        .collect();
    let started = Instant::now();
    let cpu = cpu_seconds();
    for _ in 0..120 {
        platform.draw_objects(&objects).unwrap();
    }
    println!(
        "120 unpaced 22-object frames: {:.3}ms wall, {:.6}s CPU",
        started.elapsed().as_secs_f64() * 1000.0,
        cpu_seconds() - cpu
    );
    platform.hide();
    // A synchronous Shell-style callback can arrive while GetMessage is waiting.
    // It must post a wake itself, without needing another mouse click.
    pump();
    while platform.pending_event().is_some() {}
    let owner = platform.control.0.0 as usize;
    let sender = std::thread::spawn(move || unsafe {
        let hwnd = HWND(owner as *mut _);
        SendMessageW(hwnd, WM_COMMAND, Some(WPARAM(2)), Some(LPARAM(0)));
        std::thread::sleep(Duration::from_millis(50));
        // Bounded failure sentinel: an absent wake fails the assertion rather than hanging the test.
        let _ = PostMessageW(Some(hwnd), EVENTS_READY, WPARAM(99), LPARAM(0));
    });
    let mut wake = MSG::default();
    assert!(
        unsafe {
            GetMessageW(
                &mut wake,
                Some(platform.control.0),
                EVENTS_READY,
                EVENTS_READY,
            )
        }
        .as_bool()
    );
    assert_eq!(wake.wParam.0, 0);
    sender.join().unwrap();
    assert!(matches!(platform.pending_event(), Some(Event::Hide)));
    pump();
    while platform.pending_event().is_some() {}
    unsafe {
        SendMessageW(
            platform.actor.0,
            WM_LBUTTONDBLCLK,
            Some(WPARAM(0)),
            Some(LPARAM(0)),
        );
    }
    assert!(EVENTS.with_borrow_mut(|q| {
        q.iter()
            .any(|e| matches!(e, NativeEvent::Mouse(WM_LBUTTONDBLCLK, _)))
    }));
    platform.release_capture();
    pump();
    while platform.pending_event().is_some() {}
    request_tray_menu();
    request_tray_menu();
    assert_eq!(
        EVENTS.with_borrow(|q| q
            .iter()
            .filter(|e| matches!(e, NativeEvent::TrayMenu))
            .count()),
        1
    );
    assert!(platform.pending_event().is_none()); // No tray is installed by this offscreen test.
    unsafe {
        SendMessageW(
            platform.control.0,
            WM_HOTKEY,
            Some(WPARAM(RESTART_HOTKEY as usize)),
            Some(LPARAM(0)),
        );
    }
    assert!(matches!(platform.pending_event(), Some(Event::Restart)));
    let written = std::cell::Cell::new(false);
    assert!(!platform.save_settings(
        Settings {
            shortcut: EXIT_SHORTCUT,
            ..Settings::default()
        },
        || {
            written.set(true);
            Ok(())
        }
    ));
    assert!(!written.get());
    assert!(!platform.save_settings(
        Settings {
            shortcut: RESTART_SHORTCUT,
            ..Settings::default()
        },
        || {
            written.set(true);
            Ok(())
        }
    ));
    assert!(!written.get());
    CAPTURING.with(|v| v.set(true));
    enqueue(NativeEvent::OpenPanel);
    unsafe {
        SendMessageW(
            platform.control.0,
            WM_HOTKEY,
            Some(WPARAM(EXIT_HOTKEY as usize)),
            Some(LPARAM(0)),
        );
    }
    assert!(
        matches!(platform.pending_event(), Some(Event::Quit)),
        "exit must precede queued panel/menu actions even during shortcut capture"
    );
    QUIT_REQUESTED.with(|v| v.set(false));
    unsafe {
        SendMessageW(
            platform.control.0,
            WM_COMMAND,
            Some(WPARAM(104)),
            Some(LPARAM(0)),
        );
    }
    assert!(
        matches!(platform.pending_event(), Some(Event::Quit)),
        "external normal Exit command must have the same priority as the hotkey"
    );
    CAPTURING.with(|v| v.set(false));
    let handles = [
        platform.control.0,
        platform.actor.0,
        platform.preview.0,
        platform.scenery.0,
    ];
    drop(platform);
    unsafe {
        assert!(handles.into_iter().all(|h| !IsWindow(Some(h)).as_bool()));
    }
}

#[test]
#[ignore = "Offscreen native rendering benchmark and keyboard routing"]
fn new_games_render_and_input_measurements() {
    use crate::games::{angry_birds, blocks, goal_hockey};
    use std::sync::Arc;
    let mut platform = Platform::create(false).unwrap();
    let pixel_width = platform.area.rect.right - platform.area.rect.left;
    let pixel_height = platform.area.rect.bottom - platform.area.rect.top;
    platform.area.rect = RECT {
        left: -32000,
        top: -32000,
        right: -32000 + pixel_width,
        bottom: -32000 + pixel_height,
    };
    let (w, h) = platform.dimensions();
    let image = Arc::new(Icon {
        width: 64,
        height: 64,
        pixels: vec![0xff8ab6e8; 64 * 64],
    });
    let icons = vec![image.clone()];
    let mut blocks = blocks::Game::new(w, h);
    let mut angry_birds = angry_birds::Game::new(w, h);
    let mut hockey = goal_hockey::Game::new(w, h);
    for game in 0..3 {
        let scene = match game {
            0 => blocks.scenery(Language::English),
            1 => angry_birds.scenery(Language::English),
            _ => hockey.scenery(&icons, Language::English),
        };
        platform.set_scene(&scene).unwrap();
        let started = Instant::now();
        let cpu = cpu_seconds();
        for _ in 0..120 {
            let objects = match game {
                0 => {
                    blocks.update(1.0 / 60.0);
                    blocks.objects(&icons, Language::English)
                }
                1 => {
                    angry_birds.update(1.0 / 60.0);
                    angry_birds.objects(&icons, Language::English)
                }
                _ => {
                    hockey.update(1.0 / 60.0);
                    hockey.objects(&icons, Language::English)
                }
            };
            platform.draw_objects(&objects).unwrap();
        }
        println!(
            "Game {game}: 120 unpaced update/render/present calls {:.3}ms wall, {:.6}s CPU",
            started.elapsed().as_secs_f64() * 1000.0,
            cpu_seconds() - cpu
        );
        platform.hide();
    }
    platform.keyboard_input(true);
    let full_board = (0..200)
        .map(|i| Primitive::Image {
            at: Point::new(
                200.0 + (i % 10) as f32 * 28.0,
                80.0 + (i / 10) as f32 * 28.0,
            ),
            size: Point::new(24.0, 24.0),
            image: image.clone(),
        })
        .collect::<Vec<_>>();
    let began = Instant::now();
    for _ in 0..120 {
        platform.draw_objects(&full_board).unwrap();
    }
    println!(
        "Full 200-icon board: 120 unpaced frames {:.3}ms wall",
        began.elapsed().as_secs_f64() * 1000.0
    );
    // Exercise a near-full board and transformed icons at the current desktop DPI.
    let started = Instant::now();
    for frame in 0..120 {
        let objects = (0..200)
            .map(|i| Primitive::Sprite {
                center: Point::new(
                    200.0 + (i % 10) as f32 * 28.0,
                    80.0 + (i / 10) as f32 * 28.0,
                ),
                size: Point::new(24.0, 24.0),
                angle: frame as f32 * 0.015,
                opacity: 0.8,
                image: image.clone(),
            })
            .collect::<Vec<_>>();
        platform.draw_objects(&objects).unwrap();
    }
    println!(
        "200 rotated icons: 120 unpaced frames {:.3}ms wall",
        started.elapsed().as_secs_f64() * 1000.0
    );
    pump();
    while platform.pending_event().is_some() {}
    unsafe {
        SendMessageW(
            platform.actor.0,
            WM_KEYDOWN,
            Some(WPARAM(37)),
            Some(LPARAM(0)),
        );
        SendMessageW(
            platform.actor.0,
            WM_KEYDOWN,
            Some(WPARAM(37)),
            Some(LPARAM(1 << 30)),
        );
        SendMessageW(
            platform.actor.0,
            WM_KEYUP,
            Some(WPARAM(37)),
            Some(LPARAM(0)),
        );
    }
    assert!(matches!(
        EVENTS.with_borrow_mut(|q| q.pop_front()),
        Some(NativeEvent::Key(GameKey::Left, true))
    ));
    assert!(matches!(
        EVENTS.with_borrow_mut(|q| q.pop_front()),
        Some(NativeEvent::Key(GameKey::Left, false))
    ));
    assert!(platform.pending_event().is_none());
    platform.animate(true).unwrap();
    platform.hide();
    assert!(!platform.timer);
    pump();
    let cpu = cpu_seconds();
    std::thread::sleep(Duration::from_secs(2));
    println!("New games hidden 2s CPU: {:.6}s", cpu_seconds() - cpu);
}

#[test]
#[ignore = "Offscreen panel animation, language transaction, and native control checks"]
fn localized_panel_animation_and_settings() {
    use crate::shared::{
        language::{LanguageChoice, Text},
        settings::SettingsPage,
    };
    let mut platform = Platform::create(false).unwrap();
    unsafe {
        SetWindowPos(
            platform.control.0,
            None,
            -32000,
            -32000,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
        )
        .unwrap();
    }
    let candidate = Settings {
        language: LanguageChoice::English,
        shortcut: Shortcut {
            modifiers: 7,
            key: 134,
        },
        ..platform.configuration
    };
    assert!(platform.save_settings(candidate, || Ok(())));
    platform.settings_page(SettingsPage {
        title: "Tetris",
        help: Some(crate::shared::language::Text::StackHelp),
        options: &[],
    });
    platform.open_settings();
    let form = platform.settings_window.as_mut().unwrap();
    unsafe {
        let help = GetDlgItem(Some(form.window.0), 18).unwrap();
        let style = GetWindowLongW(help, GWL_STYLE) as u32;
        assert_ne!(style & ES_READONLY as u32, 0);
        assert_ne!(style & WS_VSCROLL.0, 0);
        let mut text = [0u16; 2048];
        let count = GetWindowTextW(help, &mut text) as usize;
        assert!(String::from_utf16_lossy(&text[..count]).contains("Complete rows"));
    }
    form.cycle_language();
    // Draft language is not applied until a successful save.
    assert_eq!(platform.language(), Language::English);
    enqueue(NativeEvent::Command(16));
    while platform.pending_event().is_some() {}
    assert!(platform.settings_window.is_none());
    assert_eq!(platform.configuration.language, LanguageChoice::English);
    platform.open_settings();
    let candidate = Settings {
        language: LanguageChoice::Chinese,
        ..platform.configuration
    };
    assert!(!platform.save_settings(candidate, || Err(std::io::Error::other("test failure"))));
    assert_eq!(platform.language(), Language::English);
    assert!(platform.save_settings(candidate, || Ok(())));
    assert_eq!(platform.language(), Language::Chinese);
    let mut label = [0u16; 80];
    let count =
        unsafe { GetWindowTextW(GetDlgItem(Some(platform.control.0), 1).unwrap(), &mut label) };
    assert_eq!(
        String::from_utf16_lossy(&label[..count as usize]),
        Language::Chinese.text(Text::Play)
    );
    platform.game_title(5, -1);
    assert!(!panel::test_animating()); // Hidden panels settle without a timer.
    panel::paint(platform.control.0);
    pump();
    while platform.pending_event().is_some() {}
    panel::test_begin_animation(platform.control.0, 1, 1);
    assert!(panel::test_animating());
    assert!(!platform.timer);
    enqueue(NativeEvent::Command(5));
    assert!(platform.pending_event().is_none());
    enqueue(NativeEvent::Command(4));
    assert!(platform.pending_event().is_none());
    panel::test_elapsed(250);
    enqueue(NativeEvent::PanelTick);
    assert!(matches!(
        platform.pending_event(),
        Some(Event::SelectGame(-1))
    ));
    assert!(!panel::test_animating());
    panel::test_begin_animation(platform.control.0, 2, 1);
    enqueue(NativeEvent::Command(5));
    assert!(platform.pending_event().is_none());
    enqueue(NativeEvent::Command(1));
    assert!(matches!(platform.pending_event(), Some(Event::Play)));
    assert!(!panel::test_animating());
    panel::test_elapsed(250);
    assert!(panel::tick(platform.control.0).is_none());
    let started = Instant::now();
    let cpu = cpu_seconds();
    for i in 0..120 {
        if i % 16 == 0 {
            panel::test_begin_animation(platform.control.0, (i / 16) % 6, 1);
        }
        panel::test_elapsed((i % 16) as u64 * 16);
        unsafe {
            let _ = InvalidateRect(Some(platform.control.0), None, false);
        }
        panel::paint(platform.control.0);
    }
    println!(
        "120 cached carousel paints: {:.3}ms wall, {:.6}s CPU",
        started.elapsed().as_secs_f64() * 1000.0,
        cpu_seconds() - cpu
    );
    panel::settle(platform.control.0);
    pump();
    while platform.pending_event().is_some() {}
    let cpu = cpu_seconds();
    std::thread::sleep(Duration::from_secs(2));
    println!("Settled panel 2s CPU: {:.6}s", cpu_seconds() - cpu);
    pump();
    assert!(!panel::test_animating());
    assert!(!platform.timer);
    while let Some(event) = platform.pending_event() {
        assert!(!matches!(event, Event::SelectGame(_)));
    }
}

#[test]
#[ignore = "Small offscreen pause-control window and native event routing"]
fn pause_controls_route_and_hide() {
    let mut platform = Platform::create(false).unwrap();
    let width = platform.area.rect.right - platform.area.rect.left;
    let height = platform.area.rect.bottom - platform.area.rect.top;
    platform.area.rect = RECT {
        left: -32000,
        top: -32000,
        right: -32000 + width,
        bottom: -32000 + height,
    };
    platform.pause_ui(true, false).unwrap();
    let hwnd = platform.pause_menu.as_ref().unwrap().window.0;
    let mut bounds = RECT::default();
    unsafe {
        GetWindowRect(hwnd, &mut bounds).unwrap();
    }
    assert_eq!(
        bounds.right - bounds.left,
        (28.0 * platform.area.scale) as i32
    );
    assert!(!unsafe { IsWindowVisible(GetDlgItem(Some(hwnd), 201).unwrap()) }.as_bool());
    platform.pause_ui(true, true).unwrap();
    assert!(unsafe { IsWindowVisible(GetDlgItem(Some(hwnd), 201).unwrap()) }.as_bool());
    let mut paint_surface = Surface::new(42, 42).unwrap();
    paint_surface.clear();
    let item = DRAWITEMSTRUCT {
        CtlID: 200,
        hwndItem: unsafe { GetDlgItem(Some(hwnd), 200).unwrap() },
        hDC: paint_surface.dc,
        rcItem: RECT {
            right: 42,
            bottom: 42,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            hwnd,
            WM_DRAWITEM,
            Some(WPARAM(200)),
            Some(LPARAM((&item as *const DRAWITEMSTRUCT) as isize)),
        );
    }
    assert_ne!(
        unsafe { GetPixel(paint_surface.dc, 10, 10) }.0,
        0,
        "The gear button must actually paint"
    );

    pump();
    while platform.pending_event().is_some() {}
    for id in 200..=204 {
        unsafe {
            SendMessageW(hwnd, WM_COMMAND, Some(WPARAM(id)), Some(LPARAM(0)));
        }
        let event = platform.pending_event().unwrap();
        assert!(matches!(
            (id, event),
            (200, Event::PauseToggle)
                | (201, Event::Resume)
                | (202, Event::GameSettings)
                | (203, Event::Restart)
                | (204, Event::Hide)
        ));
    }
    platform.hide();
    assert!(!unsafe { IsWindowVisible(hwnd) }.as_bool());
    assert!(!platform.timer);
}

#[test]
#[ignore = "Focused offscreen Hotkey rendering comparison and sprite lifetime"]
fn hockey_render_cost() {
    use crate::games::goal_hockey;
    let mut platform = Platform::create(false).unwrap();
    let pw = platform.area.rect.right - platform.area.rect.left;
    let ph = platform.area.rect.bottom - platform.area.rect.top;
    platform.area.rect = RECT {
        left: -32000,
        top: -32000,
        right: -32000 + pw,
        bottom: -32000 + ph,
    };
    let (w, h) = platform.dimensions();
    let game = goal_hockey::Game::new(w, h);
    let icons = vec![std::sync::Arc::new(Icon {
        width: 64,
        height: 64,
        pixels: vec![0xffaaccdd; 4096],
    })];
    let groups = game.sprite_shapes(&icons);
    let initial = game.sprite_positions();
    let scene = game.scenery(&icons, Language::English);
    let positions = |i: usize| {
        let mut p = initial;
        let t = i as f32 / 120.0;
        p[0].y += (t * 12.0).sin() * 60.0;
        p[1].y += (t * 9.0).sin() * 60.0;
        p[2].x = w * 0.2 + w * 0.6 * t;
        p[2].y += (t * 10.0).sin() * 80.0;
        p
    };
    platform.set_scene(&scene).unwrap();
    let before = Instant::now();
    let cpu = cpu_seconds();
    for i in 0..120 {
        let mut objects = vec![];
        for (group, p) in groups.iter().zip(positions(i)) {
            for primitive in group {
                let mut primitive = primitive.clone();
                match &mut primitive {
                    Primitive::Circle { center, .. } => {
                        center.x += p.x;
                        center.y += p.y;
                    }
                    Primitive::Line { from, to, .. } => {
                        from.x += p.x;
                        from.y += p.y;
                        to.x += p.x;
                        to.y += p.y;
                    }
                    Primitive::Image { at, .. } => {
                        at.x += p.x;
                        at.y += p.y;
                    }
                    _ => {}
                }
                objects.push(primitive);
            }
        }
        objects.extend(
            scene
                .iter()
                .filter(|p| matches!(p, Primitive::Text { .. }))
                .cloned(),
        );
        platform.draw_objects(&objects).unwrap();
    }
    let legacy_pixels = {
        let (w, h) = platform.objects_surface.as_ref().unwrap().size();
        (w * h) as usize
    };
    println!(
        "Composite baseline, 120 moving frames: {:.3}ms wall, {:.6}s CPU; {} pixels",
        before.elapsed().as_secs_f64() * 1000.0,
        cpu_seconds() - cpu,
        legacy_pixels
    );
    platform.hide();
    platform.set_scene(&scene).unwrap();
    platform.set_moving_sprites(&groups).unwrap();
    platform.move_sprites(&initial).unwrap();
    platform.sync_layers();
    let pixels = platform.moving_sprites.as_ref().unwrap().pixel_count();
    assert!(pixels * 20 < legacy_pixels);
    let handles = platform
        .moving_sprites
        .as_ref()
        .unwrap()
        .handles()
        .collect::<Vec<_>>();
    assert_eq!(handles[0], platform.actor.0);
    for &hwnd in &handles[1..] {
        let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
        assert_ne!(style & WS_EX_TRANSPARENT.0, 0);
        assert_ne!(style & WS_EX_NOACTIVATE.0, 0);
    }
    let before = Instant::now();
    let cpu = cpu_seconds();
    for i in 0..120 {
        platform.move_sprites(&positions(i)).unwrap();
    }
    println!(
        "Cached sprites, 120 moving frames: {:.3}ms wall, {:.6}s CPU; {} pixels",
        before.elapsed().as_secs_f64() * 1000.0,
        cpu_seconds() - cpu,
        pixels
    );
    platform.capture();
    assert_eq!(unsafe { GetCapture() }, platform.actor.0);
    unsafe {
        let _ = ShowWindow(handles[1], SW_HIDE);
    }
    platform.restore_layers().unwrap();
    assert!(unsafe { IsWindowVisible(handles[1]) }.as_bool());
    platform.hide();
    assert!(platform.moving_sprites.is_none());
    assert!(unsafe { GetCapture() }.is_invalid());
    for &hwnd in &handles[1..] {
        assert!(!unsafe { IsWindow(Some(hwnd)) }.as_bool());
    }
    let before = cpu_seconds();
    std::thread::sleep(Duration::from_secs(2));
    println!("Hidden 2s CPU: {:.6}s", cpu_seconds() - before);
}

#[test]
#[ignore = "Owned-window keyboard routing for Snooker Shift/arrow/Space controls"]
fn snooker_keyboard_routes_shift_and_space_once() {
    let mut platform = Platform::create(false).unwrap();
    platform.keyboard_input(true);
    while platform.pending_event().is_some() {}
    for (message, key, flags) in [
        (WM_KEYDOWN, 16, 0),
        (WM_KEYDOWN, 38, 0),
        (WM_KEYUP, 38, 0),
        (WM_KEYUP, 16, 0),
        (WM_KEYDOWN, 32, 0),
        (WM_KEYDOWN, 32, 1 << 30),
        (WM_KEYUP, 32, 0),
    ] {
        unsafe {
            SendMessageW(
                platform.actor.0,
                message,
                Some(WPARAM(key)),
                Some(LPARAM(flags)),
            );
        }
    }
    let mut events = vec![];
    // Check native key translation separately from the foreground eligibility gate.
    while let Some(event) = EVENTS.with_borrow_mut(|q| q.pop_front()) {
        if let NativeEvent::Key(key, down) = event {
            events.push((key, down));
        }
    }
    assert_eq!(
        events,
        vec![
            (GameKey::Shift, true),
            (GameKey::Up, true),
            (GameKey::Up, false),
            (GameKey::Shift, false),
            (GameKey::Space, true),
            (GameKey::Space, false)
        ]
    );
    platform.keyboard_input(false);
}

#[test]
#[ignore = "Owned-window foreground input guard and queued-input cleanup"]
fn foreground_input_isolation_and_pause_latch() {
    let mut platform = Platform::create(false).unwrap();
    while platform.pending_event().is_some() {}
    platform.controls_enabled(true);
    platform
        .aim_mouse
        .replace(Some(input::ForegroundMouse::new(platform.actor.0).unwrap()));
    AIM_MOUSE_ENABLED.with(|v| v.set(true));
    let queue_input = || {
        enqueue(NativeEvent::Key(GameKey::Space, true));
        enqueue(NativeEvent::RawMouse(
            input::MouseSample {
                moved: true,
                wheel: 120,
            },
            POINT::default(),
        ));
        enqueue(NativeEvent::Mouse(WM_LBUTTONDOWN, POINT::default()));
    };
    queue_input();
    platform.controls_enabled(false);
    assert!(platform.aim_mouse.borrow().is_none());
    assert!(!AIM_MOUSE_ENABLED.with(|v| v.get()));
    assert!(EVENTS.with_borrow(|q| q.iter().all(|e| !matches!(
        e,
        NativeEvent::Key(..) | NativeEvent::Mouse(..) | NativeEvent::RawMouse(..)
    ))));
    assert!(!platform.playground_window(platform.control.0));
    assert!(!external_window(platform.control.0)); // Our own launcher is not an external switch.
    let foreign_foreground = unsafe { GetForegroundWindow() };
    if external_window(foreign_foreground) {
        assert!(!platform.playground_window(foreign_foreground));
    }
    platform.controls_enabled(true);
    queue_input();
    EXTERNAL_FOCUS.with(|v| v.set(true));
    assert!(matches!(
        platform.pending_event(),
        Some(Event::ExternalFocus)
    ));
    assert!(!platform.controls_enabled);
    assert!(platform.aim_mouse.borrow().is_none());
    queue_input();
    assert!(platform.pending_event().is_none()); // Even input queued after pause is gated.
    platform.controls_enabled(true);
    assert!(platform.pending_event().is_none());
    platform.hide();
}

#[test]
#[ignore = "Startup-only timer, Shell identity and bounded diagnostic checks"]
fn startup_polling_stops_and_diagnostics_are_actionable() {
    let mut platform = Platform::create(false).unwrap();
    assert!(!is_desktop_window(platform.control.0));
    assert!(!is_desktop_window(platform.actor.0));
    let shell = unsafe { GetShellWindow() };
    if !shell.is_invalid() {
        assert!(is_desktop_window(shell));
    }
    platform.start_polling().unwrap();
    std::thread::sleep(Duration::from_millis(120));
    pump();
    assert!(std::iter::from_fn(|| platform.pending_event()).any(|e| matches!(e, Event::StartPoll)));
    assert!(platform.start_timer_running()); // Periodic, not a single timeout notification.
    platform.hide();
    std::thread::sleep(Duration::from_millis(120));
    pump();
    assert!(!platform.start_timer_running());
    assert!(
        !std::iter::from_fn(|| platform.pending_event()).any(|e| matches!(e, Event::StartPoll))
    );
    platform.startup_diagnostic("test-stage", Duration::from_millis(125), Some(E_FAIL.0), 0);
    let text = std::fs::read_to_string("target/startup-diagnostics-test.txt").unwrap();
    for field in [
        "stage=test-stage",
        "elapsed_ms=125",
        "windows=10.0.",
        "hresult=0x80004005",
        "dpi=",
        "foreground_class=",
        "icon_loading=",
    ] {
        assert!(text.contains(field), "missing diagnostic field: {field}");
    }
    assert!(!text.contains("title=") && !text.contains("filename="));
}
