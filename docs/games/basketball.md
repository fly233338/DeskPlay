# Basketball

See [desktop controls](../desktop_controls.md) for the tray, settings and current validation results.

## Gameplay

- Play or the configurable Ctrl+Alt+Z shortcut shows the desktop and enters the game. Drag backward from the current icon to throw;
  right-click cancels aiming, Esc hides, and R clears the score and starts a new ball.
- The hoop and launch point randomize after every completed throw, within a reachable region. Two 32 DIP desktop icons
  represent its colliders, with 120 DIP center spacing and an 88 DIP clear opening.
  The ball diameter stays 48 DIP. Five 32 DIP icons form the 32 by 160 DIP backboard collider, whose bottom is 12 DIP above the rim icons; no net is drawn.
  Real desktop items never participate in collisions.
- Gravity, drag gain and maximum speed retain the prototype values: 800 DIP/s², 5 and
  900 DIP/s. Simulation uses 120 Hz steps and subdivides fast displacements to avoid tunneling.
- Left/right/bottom boundaries rebound with damping; the ground reduces horizontal speed.
  The top is open: balls can leave and re-enter the view. Painting is clipped to the selected
  work area so it does not spill onto an adjoining monitor. The taskbar is excluded.
- Each completed shot gets a new origin to the right of the hoop, starting at a 420 DIP horizontal separation and randomizing farther outward. Narrow work areas reduce the minimum only when necessary. Height varies both above and below the hoop by up to 280 DIP; the projectile reach envelope restricts distance/height combinations so they remain reachable. Pull space and screen margins remain reserved. Aiming cancellation keeps the origin.
- A downward crossing through the radius-adjusted opening scores two points once per shot.
  Board/rim bounces can precede a score. Score and a short +2 appear beside the hoop.
- Scored shots reset after one second; misses reset after settling on the ground or six seconds.
  Hide cancels the shot but preserves points. Resume preserves the origin unless geometry changed.

## Ownership and rendering

The game owns physics, hoop geometry, origins and score. The application owns activation,
icon selection and refresh coordination. A basketball-specific application session owns its trajectory buffer and sprite/scene caches, releasing them when the game is replaced. The Windows platform consumes only shared points,
images, dots and text, without importing game types.

The transparent, click-through scenery window is updated only for geometry/score/feedback changes.
The actor reuses its compositor bitmap while moving. Preview simulation uses the same physics
step as flight. It clips only offscreen samples, allowing the descending arc to reappear, and
stops on descent 32 DIP above the rim or at earlier contact. Shots that cannot reach that height
show at most their ascending portion. Idle/hidden states do not keep an animation timer running.
Alt+Tab does not cancel a flying ball or hide the game; geometry changes retain points.

## Desktop images

All visible desktop item types are eligible; the hidden-item attribute is still excluded and
Windows' hidden-desktop-icons preference is respected. Scan at most 128 items, retaining up to
22 randomly sampled images. A single worker handles initial load and subsequent entry refreshes. The UI does not
wait for extraction. New results take effect only at a ready ball; a flying icon does not change.

The old shortcut-only filter rejected the eight current desktop view items. A second issue was
verified visually: IShellItemImageFactory returned identical generic paper images, even though
calls succeeded. For local items, SHGetFileInfo now supplies the actual Shell icon; HICON lifetime
and alpha/mask conversion are owned explicitly. Desktop item images are fitted proportionally
with no orange backing. If no icons are available, simple circles keep the ball and hoop visible. There is no separate basketball-image setting.

Slow/network/cloud/reparse items remain memory/cache-only. A local .lnk is eligible for extraction
only if its stored target and optional icon path identify ordinary local files; no Resolve call is
made. No thumbnails, document-content reads, launches, moves or layout changes are requested.
Diagnostics contain counts and errors, not filenames, and do not appear in the control panel.

## Earlier playable-loop validation — 2026-12-05

The measurements below precede tray/settings and artwork. Current results are in the desktop-controls record.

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
2. Refine the implemented tray/settings and desktop layer behavior based on interactive feedback.
3. Add restrained streak/high-score/net feedback. Audio and localization stay later. Snooker and Curling use the shared application lifecycle.


## Manual placement

The waiting ball participates in shared virtual-icon placement: double-click, hold the second press and drag, then release. The new location becomes this ball's throw origin without clearing score or launching a shot. The ball stays inside the work area and outside the rim/backboard colliders. An interrupted drag returns to its original location. Flight disables placement; normal completed shots still choose the next random origin. Placement does not move the hoop or any real desktop item. Cancelling or pausing preserves the current hoop.
