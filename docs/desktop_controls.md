# Desktop controls

## Interface and lifecycle

The main panel is 320 × 232 DIP with the existing dark rounded style. Previous/next arrows
cycle the implemented game list, currently just IconHoop; they do not restart the session.
Closing the panel hides it to the tray. The tray's Open, Play/Hide, Restart, Settings and Exit
commands distinguish hiding a game, hiding a panel and terminating the process. The first panel
close has a short tray notification. Exit tears down overlays, hooks, timers, tray and hotkeys.
Explorer's TaskbarCreated message re-adds the notification icon without a polling loop.

Ctrl+Alt+Z is the default global start/hide toggle. Starting through the button, tray or shortcut
uses the existing Show Desktop path. Hiding cancels the current shot and preserves points.
Esc remains a game-local hide key; R restarts the session.

Alt+Tab no longer disables the game. Flight and scoring continue behind ordinary applications;
leaving the desktop cancels only an in-progress aim and releases capture. Foreground and root
window notifications coalesce layer updates; no window enumeration occurs per animation frame.
The tool windows are inserted below ordinary windows and above the desktop, without activation,
topmost flags, Explorer parenting or injection. Lock/suspend pauses updates; resume resets the
clock without taking foreground focus. A prolonged native modal-menu dispatch gap is discarded,
rather than cancelling a shot or simulating a large jump.

## Settings

A separate compact native page contains only:

- Shortcut: modifier(s) plus a letter, digit or function key; default Ctrl+Alt+Z.
- Object: Desktop icons (default, with basketball fallback) or Basketball.
- Aim line: On by default.

Save applies changes and writes UTF-8 settings.ini under LOCALAPPDATA/DeskPlay. Defaults edits
only the draft; closing discards unsaved changes. Shortcut registration is staged before saving:
a conflict or persistence error leaves the old registration and live settings intact. No database,
UI runtime, global keyboard hook, audio, startup service or extra theme was added. Image-source
changes wait until a ready ball, and aim-line visibility applies immediately.

Main/settings controls reflow on DPI messages. Keyboard focus and native button accessibility
are retained. The settings shortcut is captured only while its focused button is listening.

## Validation — 2026-12-05

Windows 10 build 19045, 150% scale, Intel Core i5-1035G1 (8 logical CPUs).

- cargo fmt --check, cargo clippy --all-targets -- -D warnings and release build passed.
- 14 ordinary tests passed, including settings round-trip/validation, high-arc re-entry,
  shortened prediction and existing collision/score tests; 2 explicit native tests passed.
- Native checks exercised registration conflicts and failed-save rollback, verified overlays
  remain below a temporary ordinary window without changing foreground, and checked teardown.
- 100 offscreen show/capture/hide cycles: GDI 44 → 44, USER 15 → 15. Hidden 2-second CPU sample:
  0.000 seconds. Default user hotkeys and real settings files are not changed by these tests.
- Main panel, settings and gameplay were rendered offscreen and visually inspected.
- Independent release process: 438,272 bytes (428 KiB); after 3 seconds warm-up, working set
  16.22 MiB and private memory 6.22 MiB. Next 5 seconds consumed 0.000 measured CPU seconds.
  These short local samples are not a frame-rate or cross-machine performance guarantee.

The computer-use helper still fails to launch its app-server (OS error 3), including retry/reset.
Actual tray clicks, keyboard navigation, Alt+Tab/Win+D composition, lock/resume and Explorer restart
therefore remain manual acceptance items. Multiple monitors, Windows 11 and other DPI values
are not claimed verified. Native API/style tests do not replace that interactive validation.

See [IconHoop](games/icon_hoop.md) for gameplay and [artwork provenance](../assets/icon_hoop/provenance.md)
for the built-in ImageGen prompts and embedded PNG assets.
