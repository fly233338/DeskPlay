# Stage 0 validation

> Historical prototype record. The current playable loop and icon-source corrections are documented in [Basketball](games/basketball.md).

Date: 2026-12-05. Windows 10 build 19045, Intel Core i5-1035G1,
8 logical CPUs, 150% scaling. Game work area after margins: 2512 × 1392 px.

## Implemented

- Native dark rounded panel, Play / Hide / close, keyboard-accessible native buttons.
- Independent layered sprite and fully click-through trajectory window; no topmost window,
  Explorer embedding, desktop modification, UI framework, or continuous idle rendering.
- One reverse-drag projectile, fixed 120 Hz simulation, matching preview, capture cancellation,
  hotkey toggle, Esc hide, foreground-change hide, out-of-bounds reset.
- Read-only Shell desktop view, at most 128 inspected items and 8 cached shortcut images.
  Cache/memory-only image requests; built-in ball when no image is available.
- Stage 1 launcher/tray/settings and stage 2 basketball collision/scoring remain out of scope.

## Reproduce

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --release -- --ignored --nocapture --test-threads=1
cargo build --release
.\target\release\deskplay.exe
```

Click Play to show the desktop and enter the game automatically. Ctrl+Alt+H resumes only
when the desktop is available. Drag backward and release to throw;
right-click cancels aiming, Esc hides during game interaction. Close the panel to exit.
The panel title area is draggable. Explicit Play uses Shell.MinimizeAll; the global shortcut
does not minimize other applications. Foreground events complete startup without polling;
a one-shot timeout cancels an unsuccessful start. Hide/quit do not restore other applications.

Ordinary tests cover click-vs-drag (including off-center clicks), force limiting,
trajectory agreement, reset and hidden-session state. The offline panel preview is
written to `target/panel-preview.bmp`. Native tests run explicitly and keep stress-test
windows offscreen, avoiding the rapid visible flashing noticed during the initial run.

## Measurements and evidence

- Release EXE: 189,440 bytes (185 KiB).
- Independent release process, launched hidden, after 3 seconds of warm-up:
  working set 11.12 MiB, private memory 2.29 MiB; 0.000 seconds CPU time in the next
  5 seconds. A short sample at OS accounting resolution is not a guarantee of zero CPU.
- Before opting this text-input-free process out of IME, working set was 64.25 MiB.
  Loaded-module inspection found input-method DLLs; the same sampling procedure after
  `ImmDisableIME` found none of those modules. System input-method preferences are unchanged.
- Native checks verify layered presentation, mouse-capture release, Esc message routing,
  stopping the animation timer, hidden window state, tool-window styles, and HWND destruction.
- Final native tests: 100 offscreen show/capture/hide cycles, GDI 3 → 3 and USER 10 → 10.
- Native hide paths measured 3.14–4.98 ms; 300 unpaced sprite updates took 220.08 ms
  wall time / 0.09375 seconds CPU. Native test working set was 11.34 MiB. These are API-path measurements,
  not end-to-end input latency, visible FPS, or a 4K performance certification.
- Shell probe succeeded but returned zero usable cached icons on this desktop; fallback works.
  Actual desktop-icon image appearance still needs a desktop with eligible cached icons.
- The dark panel was rendered offscreen and visually inspected. Panel painting is buffered;
  flying sprites reuse their compositor bitmap and move without repeated bitmap uploads or
  repeated ShowWindow calls. This addresses redundant repainting, but does not certify that
  every desktop composition scenario is flicker-free.

## Still needs interactive verification

The computer-use helper could not start its app-server (OS error 3), including its documented
retry/reset sequence. Real mouse click-through, drag-outside-window, Alt+Tab / Win+D behavior,
foreground switching, and final live panel appearance are therefore not marked manually passed.
Windows 11, 125% / 200% scaling, multiple monitors, 4K, taskbar auto-hide and third-party desktop
tools also remain unverified. Recheck these before extending the prototype into stage 1.

The current icon source is a startup cache sample of shortcuts, not a complete icon selection
or refresh feature. Settings, lock/session notifications and Explorer recovery belong to later
stages. No requirements document or README was created or changed.

Native references: [layered window behavior](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features),
[Shell image cache](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitemimagefactory-getimage),
[process-local IME opt-out](https://learn.microsoft.com/en-us/windows/win32/api/imm/nf-imm-immdisableime).

## One-click Play follow-up

Play now requests the desktop through the Windows Shell and automatically starts when the
desktop reaches the foreground. Hide cancels a pending start. This replaces the previous
manual Show Desktop prerequisite for the button. Interactive Shell-transition verification
remains pending; compilation and core state checks are run for this change.
