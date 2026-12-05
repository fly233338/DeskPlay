# Desktop controls

## Interface and lifecycle

The main panel is 320 × 232 DIP with the existing dark rounded style. Previous/next arrows
select the implemented game list. Selection ends the current session; Play starts the selected game.
Closing the panel hides it to the tray. The tray's Open, Play/Hide, Restart, Settings and Exit
commands distinguish hiding a game, hiding a panel and terminating the process. The first panel
close has a short tray notification. Exit tears down overlays, hooks, timers, tray and hotkeys.
Explorer's TaskbarCreated message re-adds the notification icon without a polling loop.

Ctrl+Alt+Z is the default global start/hide toggle. Starting through the button, tray or shortcut
uses the existing Show Desktop path. Hiding cancels the current shot and preserves points.
Esc remains a game-local hide key; R or the global Ctrl+Alt+R restarts the selected game. Ctrl+Alt+Q is the fixed global Exit shortcut, including while a tray menu is open.

Alt+Tab no longer disables the game. Flight and scoring continue behind ordinary applications;
leaving the desktop cancels only an in-progress aim and releases capture. Foreground and root
window notifications coalesce layer updates; no window enumeration occurs per animation frame.
The tool windows are inserted below ordinary windows and above the desktop, without activation,
topmost flags, Explorer parenting or injection. Lock/suspend rolls back an unfinished throw and releases desktop hiding; resume restores the
game without taking foreground focus. A prolonged native modal-menu dispatch gap is discarded,
rather than cancelling a shot or simulating a large jump.

## Settings

The compact dark settings page follows the selected game. The application supplies its title and option descriptors; the Windows layer renders generic controls and never references game implementations.

- Shared Shortcut: one global key combination, default Ctrl+Alt+Z.
- Basketball: Object and Aim line, preserving existing values.
- Snooker: Aim line On, Foul penalty Off by default.
- Curling: Sensitivity Low by default, optionally Normal.

Save updates the draft without replacing other games' values. Defaults resets the current game's fields, the shared shortcut, and language back to Follow system. Selection changes close and discard an open draft. Existing settings.ini keys remain valid; missing new fields take defaults. New saves include all fields. No additional dependency, configuration framework or game-specific hotkey is introduced. Registration/save failure retains the current live configuration.

Native keyboard navigation and DPI reflow remain in place. Shortcut capture runs only while its button is listening. Basketball image-source changes during flight wait until the next ball.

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

See [Basketball](games/basketball.md) for gameplay and [artwork provenance](../assets/basketball/provenance.md)
for the built-in ImageGen prompts and embedded PNG assets.

## Multi-game update

The arrows select Basketball, Snooker or Curling; selection ends the current game and Play starts the selected one. The native platform consumes only generic drawing data. The application dispatches to concrete game types; no plugin framework or additional dependencies are introduced.

On entry, finish the asynchronous icon read before temporarily hiding Explorer's desktop list view. A scoped visibility guard restores the view on Hide, Esc, selection change, normal exit or a returned error. Originally hidden icons stay hidden. This does not modify the persisted desktop-icon preference, files, or item positions. Alt+Tab keeps both the game and the temporary hiding active. Suspend releases the visibility guard and resume reacquires it. Forced termination cannot run cleanup; no watchdog is installed.

The original three-game release kept the Basketball-only settings form; the current scoped page is described above.

First-batch checks: 18 ordinary tests plus three explicit Windows tests passed, including hiding/restoring the real Shell view, reading eight current icons, and unchanged GDI/USER handle counts over 100 offscreen lifecycle cycles. Live game mouse interaction remains unverified. Earlier binary and memory measurements above describe the previous release.

## Final three-game validation — 2026-12-05

- Basketball, Snooker and Curling are selectable in both directions; only one concrete game session exists at a time. Basketball artwork is decoded on demand and released when switching away.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, 22 ordinary tests, three explicit Windows tests and `cargo build --release` passed.
- The native tests successfully hid/restored the current desktop list view and read all eight visible desktop icons. Originally hidden-view handling and forced-process-termination recovery were not exercised on the real desktop; forced termination cannot execute the scoped restoration.
- The moving-object bitmap is cropped to occupied bounds in 32-pixel increments, reused at unchanged dimensions and freed on Hide. Static table/house artwork remains on its separate click-through layer.
- On the same local 150% DPI environment, 120 unpaced offscreen frames of 22 circles took 664.874 ms wall / 0.640625 CPU seconds, versus 1385.822 ms / 1.375000 CPU seconds with the full-area bitmap. This is a synthetic rendering comparison, not real gameplay FPS or a full-icon benchmark.
- The native lifecycle check still reported GDI 44 → 44 and USER 15 → 15 after 100 cycles. Hidden 2-second CPU time was 0.000 seconds. Native hide calls measured 11.859 ms during capture and 6.873 ms during animation; these are not end-to-end input latency measurements.
- Final release: 472,064 bytes (461 KiB). A newly started release process with the main panel and tray visible, after three seconds warm-up, used 14.61 MiB working set and 4.44 MiB private memory. The next five seconds used 0.000 measured CPU seconds. Gameplay memory varies with the occupied drawing area.
- Both new layouts were rendered and visually inspected offline. The Windows computer-use helper was attempted again and failed with app-server OS error 3; real swipe/sweep feel, pocket difficulty, tray clicks, Alt+Tab, Explorer restart, other DPI settings and multiple monitors remain manual acceptance items.

See [Snooker](games/snooker.md) and [Curling](games/curling.md) for controls and deliberate rule simplifications. Work-area size changes start a fitted Snooker rack (retaining score) or a fresh Curling round; neither game persists a session across process exits.


## Scoped settings and subtle layouts — 2026-12-05

The Snooker/Curling work area now has zero extra inset; Basketball keeps its existing 16 DIP inset. Snooker removes the centred 2:1 table and renders clipped edge pockets without table/baulk lines. Curling is horizontal, borderless and rebounds at all four edges. Game documents describe the new controls and scoring defaults.

Overlay callbacks now coalesce native hide/minimize notifications with desktop layer changes. Each rendered layer retains its intended position and bitmap. When the app remains active and unsuspended, hidden/minimized layers are restored without activation; ordinary desktop coverage is handled by the existing non-topmost ordering. Hide clears requested layers before calling native APIs, so queued notifications cannot resurrect a hidden game. There is no polling timer, keyboard interception, Explorer parenting or forced topmost window.

Verification: fmt, Clippy and 27 ordinary tests passed. Three explicit Windows tests passed, including native hide/minimize notification delivery, cached restoration without foreground changes, and no restoration after intentional Hide. The same run retained GDI 44 → 44 and USER 15 → 15 over 100 offscreen cycles; hidden 2-second CPU time was 0.000 seconds. Native hide paths were 8.769/8.829 ms; these are not end-to-end input latency measurements. The 22-circle synthetic render test took 732.154 ms for 120 unpaced frames, not a gameplay FPS measurement. Offline views of both games and each settings page were visually checked.

The computer-use helper was retried and still failed to start its app-server (OS error 3). **Actual repeated Win+D, application restoration after Win+D, and Win+D during still/moving/hidden gameplay remain unverified.** The native tests simulate owned-window hide/minimize events and are not presented as a completed Win+D acceptance test. Other monitor/DPI environments likewise remain unverified.

The previous release was still running during delivery. The new executable is built separately at `target/updated/release/deskplay.exe`; exit the old copy through the tray before opening the new one, so its desktop-visibility guard can restore icons normally.

The updated release build completed successfully: 477,184 bytes (466 KiB). No new dependencies were added. The independent updated binary was not started alongside the running old copy, avoiding conflicting hotkeys and competing desktop-visibility ownership.


## Tray responsiveness and cleanup — 2026-12-05

Native callbacks can run synchronously inside a blocking GetMessage call. Enqueuing their actions without posting a message left the application waiting for another user action. An empty-to-nonempty event queue now posts a lightweight wake message. Tray menu requests are coalesced while queued/open, TrackPopupMenu suppresses command notification and returns its selection directly, and redundant double-click activation handling is removed. Exit returns immediately rather than waiting behind queued panel/menu actions.

Ctrl+Alt+Q has a separate MOD_NOREPEAT registration, ends an open native popup and requests the normal application exit path. It works during settings shortcut capture and is reserved against assignment as the Play/Hide shortcut. Registration conflicts show a short status while the tray Exit command remains available. Exit still releases capture, stops animation and restores the desktop icon view before teardown.

Validation: 28 core tests, three explicit Windows tests, fmt, Clippy and release build passed. A native regression sends a synchronous callback while GetMessage waits and verifies a wake without further input. Other checks cover duplicate menu-request coalescing, reserved-key save rejection and Exit priority over pending panel actions, including shortcut capture. The Snooker regression covers a distant target: low power stops short, medium power reaches it and creates a branch, and higher power extends that branch. Actual tray mouse interaction remains manually verifiable; these native event tests do not claim an observed physical-click pass.

Directory-level deletion was blocked by automatic approval review without a more specific reason. Package-scoped Cargo clean was used instead, separately for debug/release and the previous updated target directory. Cargo reported 198.6 + 28.0 + 3.3 MiB removed. All old DeskPlay/test executables are gone; dependency build tools/caches and exported previews remain. The sole DeskPlay executable is now `DeskPlay.exe` at the project root (478,208 bytes / 467 KiB), verified against the release build SHA-256 before cleanup. It is ignored by Git. Source files, LOCALAPPDATA settings and embedded assets are unchanged.

## Stability pass: desktop ownership

A session-local named mutex is acquired before windows, hotkeys or desktop access. A second launch notifies the existing control window and exits; it does not create another tray or claim the desktop. The small `--exit` command posts the existing normal Exit action, allowing updates without terminating a process that owns hidden icons.

Before hiding a visible icon view, DeskPlay synchronously saves an atomic recovery record under LOCALAPPDATA/DeskPlay. The record identifies the view HWND, owning process ID/creation time and its originally visible state. The next owning instance restores only the matching current Shell view when the user's FWF_NOICONS preference is not set. Replaced Explorer/views and explicit hidden preferences invalidate the record without showing icons. Normal hide/exit restores and removes the record; errors keep it for another attempt. There is no watchdog or immediate post-kill recovery.

Explorer's TaskbarCreated notification recreates the tray and ends current game interaction, returning to Ready without focus theft or automatic game entry. Recovery is rechecked on the next Play. The same-directory file replacement primitive used by the record is also prepared for settings saves.

First-batch validation: 30 ordinary tests and Clippy passed. A supervised child-process test verified record survival after forced termination, named-mutex exclusion and release, and recovery by a new child. It used an owned offscreen view with parent cleanup, not the real Explorer view. A separate real desktop hide/restore smoke test passed with an isolated record. Actual Explorer restart, Win+D, lock/unlock and unprovided Windows/DPI/monitor environments remain manual acceptance items.

## Stability pass: file saves and empty scenes

Settings now use the same same-directory temporary-write, flush and native replacement path as recovery records. Failed partial writes and replacement blocked by a held file handle leave the old contents intact; native hotkey/save rollback remains unchanged. There are no backup rotations or retry loops.

An empty or fully off-work-area scene clears its bitmap, native visibility and requested layer position. Recovery notifications therefore cannot restore obsolete pixels. Native checks cover empty scenes and scenes wholly beyond either side of the work area, followed by a normal scene redraw. The targeted save-failure tests and native lifecycle checks passed; no game rules or settings schema changed.


## Stability pass: game session boundaries

Selection cycles through one fixed game list and its length. The concrete game enum remains; no Game trait, dynamic registry or plugin system is introduced. Basketball artwork, trajectory data and drawing cache keys now belong to its own application session, not the shared App state. App coordinates selection, settings, desktop lifecycle and shared icon resources. Game physics remains independent of Windows.

All 30 ordinary tests and Clippy passed after this move, including selection cycling, gameplay, settings isolation and the existing hide/restart cases. Release native checks also passed: Shell reads, real desktop visibility restoration, supervised crash/restart recovery, and the owned-window lifecycle suite. The ignored subprocess entry is a test helper, not an additional independent acceptance scenario.

Final stability measurements (Windows 10, current 150% DPI environment): release EXE 502,272 bytes (490.5 KiB). Two near-simultaneous launches left exactly one live application process; the normal `--exit` path was also exercised during replacement. After three seconds warm-up, the running release used 14.69 MiB working set / 4.60 MiB private memory and 0.000 measured CPU seconds over the following five seconds. These are short idle samples, not gameplay/frame-rate guarantees.

The final native lifecycle run retained GDI 44 → 44 and USER 15 → 15 over 100 offscreen cycles, with 0.000 CPU seconds during a two-second hidden sample. Hide API paths measured 7.851 / 3.231 ms; 120 unpaced synthetic 22-circle frames took 680.433 ms wall / 0.640625 CPU seconds. No measured resource growth appeared in that bounded run. Recovery records are separated by Windows session ID to match the named-mutex scope; concurrent different-session UI behavior is not claimed tested.

The computer-use helper was attempted again and returned app-server OS error 3. Physical Win+D/Alt+Tab, lock/unlock, real Explorer restart, Windows 11, other DPI values and multiple displays remain unverified. No simulated message test is reported as a completed interactive acceptance test. The release lives at the single project-root `DeskPlay.exe` entry; package-scoped Cargo cleanup removed intermediate DeskPlay executables after validation. Dependency caches and offline preview files remain. No new crate, game, setting, CI workflow or publication material was added; the existing windows crate additionally enables its Security API feature for the native mutex.


## Shared restart shortcut — 2026-12-05

Ctrl+Alt+R restarts the selected Basketball, Snooker or Curling session, clearing score and in-progress interaction while preserving active/hidden state. The existing native Restart action is reused; the shortcut also dismisses an open tray popup before dispatch. Its registration is independent of the configurable Play/Hide shortcut and Ctrl+Alt+Q Exit. Ctrl+Alt+R is reserved against reassignment to Play/Hide; registration failure is shown in the panel while local R and tray Restart remain available.

Curling intentionally retains the final four-stone score rather than silently clearing it. The result now displays Ctrl+Alt+R as the immediate way to play another round. Tests verify all three games reset, a completed Curling round can launch another stone, native hotkey routing and reserved-key persistence rejection. No additional settings or animation timers were introduced.


## Shared virtual-icon placement and cushion aiming

`MovableIcon` descriptors and `Placement` drag state are shared, while App handles double-click/capture/commit/cancellation once. A game supplies its currently movable objects and validates their positions. Basketball and Snooker opt in; Curling explicitly returns no placement capability and keeps its normal swipe gesture even on the second click. No new game trait, editor mode, setting or plug-in framework is introduced. Double-click means holding the second press to drag; releasing commits the last legal point. Right-click, capture loss, hiding, restart and switching games cancel a pending placement before changing lifecycle state.

Snooker uses a scoped foreground-only Raw Input mouse registration while aiming. Deltas accumulate into a virtual pointer in work-area units, allowing drag power to continue beyond screen edges. Release uses that virtual position rather than a clamped legacy cursor coordinate. Motion is batched with a fixed bound and never skips button/key/cancel message boundaries. The registration is removed on release, cancellation, focus loss, hide or teardown. The cursor is neither warped nor clipped. Absolute-position input devices fall back to ordinary cursor coordinates; no background/global mouse hook is installed.

Core tests cover shared hit testing/grab offsets, placement/rollback in both enabled games, Curling opt-out, illegal Snooker placements and full-power aiming at all four cushions. Native tests cover double-click event delivery, scoped raw-input registration/release, coalesced movement beyond the work-area boundary and preservation of the virtual pointer on mouse-up. Physical double-click/drag and high-rate mouse feel still require interactive acceptance; synthetic input events are not claimed as a physical mouse test.

Validation for this update: 34 ordinary tests, Clippy and the explicit native lifecycle/input suite passed; release build is 508,928 bytes (497 KiB). Native checks retained GDI 44/USER 15 over 100 cycles and measured 0.000 CPU seconds in the hidden two-second sample. Physical pointer feel and absolute-input devices were not manually exercised.


## Manual game transitions and languages — 2026-12-05

The current six display names are Basketball, Snooker, Curling, Stack, Bowling and Hotkey. They stay English in either UI language. Previous/next buttons and left/right keys trigger one 240 ms sliding/fading transition, with a subtle 96–100% incoming scale and six position dots. There is no autoplay. Only the latest single pending direction is retained during a transition. Play or Settings settles the current target and discards the pending direction. Hidden/minimized panels stop the animation; the Windows client-area animation preference is respected. The panel timer does not advance game simulation.

Settings remain in a separate native window. Language is shared across the panel, settings, tray and games; Follow system is the default, with explicit 简体中文 and English choices. Windows UI language, not regional formatting or timezone, determines the system choice. Chinese variants resolve to Simplified Chinese; other languages resolve to English. System language is re-evaluated at startup and when opening Settings. Save applies immediately; closing discards the draft, and persistence failures preserve the live language and hotkey. Existing settings files remain valid; the new field is language=system|zh-CN|en.

User-facing copy is in src/shared/language.rs. Game rendering takes a resolved language, while score/foul feedback stays semantic. Native text bounds use font measurement and wrapping, with cached measurements; panel transitions cache their content and output bitmaps. Chinese uses Microsoft YaHei UI and English uses Segoe UI. See interface_validation.md for validation coverage and remaining manual checks.


## Browse without leaving; desktop pause gear — 2026-12-05

The carousel selection is only a browsing selection. The concrete active game enum identifies the running session. Browsing keeps that session, its input routing and geometry; the active card retains a Playing badge and the footer names the current game. Play on the same game resumes it; Play on a different game is the only selection action that replaces the session. This does not cache six game sessions. Stack still pauses on keyboard focus loss.

A separate 28 by 28 native gear sits 16 logical pixels inside the work area's upper-left corner while a game is active. Clicking it expands a small Continue / Settings / Restart / Back to desktop menu and pauses simulation, AI and game timers without invoking game hide/rollback. Pending gestures and capture are canceled; object positions, velocities and scores are retained. Continue collapses the menu and resumes with a fresh host clock. Settings from this menu belongs to the running game, even if another card is being browsed; closing settings leaves the game paused. Restart starts the current game afresh. Esc and Back to desktop use normal overlay teardown. No full-screen input shield or new tuning settings are added.

Validation for this iteration is intentionally limited to core gameplay/lifecycle tests, a small native pause-control routing test, formatting, Clippy and the release build. Real feel and visual acceptance are left to the user; no broad settings/DPI or performance tuning run is claimed.

For this iteration, the running executable locked target/release/deskplay.exe. The new acceptance build is target/next-build/release/deskplay.exe; neither the running previous build nor the project-root DeskPlay.exe was overwritten. Exit the previous instance before opening this build.


## Wheel aiming and external-app pause

Snooker now uses actual mouse position plus arrow-key fine adjustment, with wheel power (5% per notch, fractional deltas supported). The old captured relative-drag force path is removed. Pointer tracking starts from the current cursor on focus/resume, so stationary input does not undo keyboard adjustments. Double-click icon placement keeps its existing captured drag; it temporarily disables free aiming.

Switching to an external foreground application pauses every active game without rolling the session back. Returning does not resume automatically: use Continue or Play on the current game. DeskPlay's own launcher/settings/menu windows do not count as an external application. A foreground callback latches external switches, including quick switches back; the application also checks current foreground state before dispatch. Pending game input is discarded on deactivation and rechecked against pause/foreground eligibility. Pausing clears held keys, releases capture and unregisters the foreground mouse device. No global mouse hook or background raw-input sink is used.

Validation is restricted to the input/rules checks and one native queued-input isolation test. Real Alt+Tab/hover-scroll behavior is left to user acceptance; no broad settings or performance test run is claimed for this adjustment.


## Current startup reliability — 2026-12-05

An explicit Play/Resume request owns a five-second deadline and a startup-only 100 ms timer. Foreground notifications may complete it sooner, but are no longer required. The final check tests readiness before timing out. Duplicate requests keep the original deadline; cancellation, session changes, failure and success stop the timer. Actual user input into an external foreground application cancels the pending request rather than repeatedly forcing focus. Desktop classification validates the Shell process and desktop root/view ancestry; visible wallpaper or a foreign floating toolbar is not evidence of desktop focus.

Icon extraction stays on the existing worker and never gates entry. Cached icons or geometric fallbacks are immediately usable. Late results wait until no capture/placement is active and the game is idle or paused; an empty failed refresh preserves the previous usable sample. A stalled icon worker cannot hold startup open indefinitely.

Geometry preparation, desktop protection, first-frame drawing and native presentation errors roll back through one cleanup path. It releases input and animation/start timers, hides overlays, restores the desktop visibility guard and returns the launcher with a specific bilingual reason. Resume uses the same checked path, preserving simulation state when geometry has not changed. A failed desktop restore leaves its durable recovery record intact.

The most recent request is recorded best-effort in `%LOCALAPPDATA%\DeskPlay\startup-diagnostics.txt`: stage, elapsed time, actual Windows build, DPI, HRESULT, foreground window class and icon loading state/count. It contains no desktop file names or window titles. Diagnostic write failure never blocks the game. Tests write a separate file under target/. Native tests cover the timer shutdown, desktop identity checks and diagnostic fields. On Windows 10 build 19045 at 150% DPI, a native integration check entered with zero icons and no delivered foreground notifications, then restored the real desktop after an injected post-render failure; the reported friend's Windows/desktop environment still requires verification with the updated executable and its diagnostic record.
