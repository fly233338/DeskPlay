# IconHoop — minimal playable loop

## Gameplay

- Play shows the desktop and enters the game. Drag backward from the current icon to throw;
  right-click cancels aiming, Esc hides, and R clears the score and starts a new ball.
- A fixed hoop sits on the left at 42% of work-area height. The board and two rim endpoints
  collide with the ball; the net is visual only. Desktop items never participate in collisions.
- Gravity, drag gain and maximum speed retain the prototype values: 800 DIP/s², 5 and
  900 DIP/s. Simulation uses 120 Hz steps and subdivides fast displacements to avoid tunneling.
- All four work-area boundaries rebound with damping. The ground also reduces horizontal speed.
  The work area excludes the taskbar and has an additional margin.
- Each completed shot gets a new origin to the right of the hoop. Horizontal distance is bounded
  by screen width and maximum throw speed. Origins extend up to 240 DIP above the rim but only
  64 DIP below, with smaller ranges on smaller work areas. Aiming cancellation keeps the origin.
- A downward crossing through the radius-adjusted opening scores two points once per shot.
  Board/rim bounces can precede a score. Score and a short +2 appear beside the hoop.
- Scored shots reset after one second; misses reset after settling on the ground or six seconds.
  Hide cancels the shot but preserves points. Resume preserves the origin unless geometry changed.

## Ownership and rendering

The game owns physics, hoop geometry, origins and score. The application owns activation,
icon selection and refresh coordination. The Windows platform consumes only shared points,
images, lines, circles and text, without importing game types.

The transparent, click-through scenery window is updated only for geometry/score/feedback changes.
The actor reuses its compositor bitmap while moving. Preview simulation uses the same physics
step as flight and stops at first contact. Idle/hidden states do not keep an animation timer running.

## Desktop images

All visible desktop item types are eligible; the hidden-item attribute is still excluded and
Windows' hidden-desktop-icons preference is respected. Scan at most 128 items, retaining up to
8 images. A single worker handles initial load and subsequent entry refreshes. The UI does not
wait for extraction. New results take effect only at a ready ball; a flying icon does not change.

The old shortcut-only filter rejected the eight current desktop view items. A second issue was
verified visually: IShellItemImageFactory returned identical generic paper images, even though
calls succeeded. For local items, SHGetFileInfo now supplies the actual Shell icon; HICON lifetime
and alpha/mask conversion are owned explicitly. Desktop item images are fitted proportionally
with no orange backing. The built-in fallback is a plain antialiased circle without a highlight dot.

Slow/network/cloud/reparse items remain memory/cache-only. A local .lnk is eligible for extraction
only if its stored target and optional icon path identify ordinary local files; no Resolve call is
made. No thumbnails, document-content reads, launches, moves or layout changes are requested.
Diagnostics contain counts and errors, not filenames, and do not appear in the control panel.

## Validation — 2026-12-05

- Windows 10 build 19045, 150% DPI; work area after margins: 2512 × 1392 pixels.
- Core tests cover direct/bank/rim scoring, upward rejection, duplicate-score rejection, four-wall
  and high-speed collisions, preview/flight agreement, spawn bounds/reachability, cancellation,
  timeout/settling, score preservation and the local-path extraction policy.
- Shell probe: 8 inspected, 0 filtered, 0 failures, 8 real desktop icons. The exported samples were
  visually inspected and contain presentation, folder, document and image icons, not placeholders.
- Offline gameplay and control-panel renders were visually inspected. Their black preview background
  is only the bitmap viewer's representation of transparency; the live desktop is not darkened.
- Native tests check scenery click-through styles, hiding all layers, capture release, timer stop,
  repeated resource creation/destruction and teardown. Stress-test windows are kept offscreen and
  do not register a global shortcut, so a running copy cannot block tests with a conflict dialog.
- Release EXE: 253,952 bytes (248 KiB). Independent release process after 3 seconds warm-up:
  working set 14.89 MiB, private memory 4.49 MiB, 0.000 seconds CPU during a 5-second idle sample.
  These are short local measurements, not guarantees for all machines or a measured visible FPS.
- Computer-use initialization/retry/reset still fails with app-server OS error 3. Real mouse play,
  foreground transitions, subjective feel, Windows 11, other DPI values and multiple monitors
  remain manual acceptance items. No third-party desktop compatibility claim is made.

Reproduce: cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test;
cargo test --release -- --ignored --nocapture --test-threads=1; cargo build --release.
Offline previews are under target/ and are not shipped or committed.

## Next steps

1. Test the playable loop on the real desktop, then tune bounce damping, spawn range and pacing
   from observed gameplay; verify hiding, taskbar access and remaining composition behavior.
2. Add tray access and one compact settings page, with configurable shortcut and local persistence.
3. Add restrained streak/high-score/net feedback. Audio, localization and other games stay later.
