# Six-game expansion validation

2026-12-05, Windows desktop at 144 DPI (150%), 2512 x 1392 physical-pixel work area. Release builds retain the native layered-window renderer and the existing Windows-only dependency set.

## Automated checks

- Core rules: Blocks bag/rotation/locking/clears/focus, Bowling scoring/impulses/gutters/rollback, Goal Hockey horizontal input/serve/AI/swept contacts/scoring/stalls.
- Curling follow-up: gentler initial launch, movement-driven sweeping acceleration, bounded speed, unchanged direction after rebounds, no acceleration on stationary holds or release/cancel.
- Shared integration: six-game selection, restart, hiding, resizing, scoped settings and persisted difficulty.
- Renderer: rotated bounds, clipping coverage and premultiplied opacity verified against pixel values.
- Explicit native tests: keyboard press/release and repeat filtering; animation timer teardown; capture release; Esc routing; 100 show/capture/hide cycles; layered-window restoration; actual desktop-view hide/restore.
- Native lifecycle resource counts remained GDI 44 -> 44 and USER 15 -> 15. Hidden two-second CPU samples reported 0.000000 seconds at OS accounting resolution, not a guarantee of zero CPU in all conditions.

## Rendering samples

120 unpaced update/render/present calls with synthetic cached icons, using offscreen native windows:

| Scene | Total wall time | Mean per call |
| --- | ---: | ---: |
| Blocks starting board | 251.9 ms | 2.10 ms |
| Bowling starting rack | 796.8 ms | 6.64 ms |
| Horizontal Goal Hockey | 756.5 ms | 6.30 ms |
| 200 ordinary icon grid | 511.1 ms | 4.26 ms |
| 200 rotating icons (stress case) | 2343.4 ms | 19.53 ms |

These measure the native rendering path, not visible FPS or input latency. The rotating stress case exceeds a 16.7 ms frame budget; normal Bowling rotates only ten pins, and Blocks does not rotate its individual sprites. Bitmap sources are shared cached icons; transformed drawing samples source pixels directly and does not allocate rotated bitmaps per frame.

## Visual and interactive coverage

Offline previews of all three new games were inspected, including the final border-free layouts and left/right Hockey goals. The black preview background represents transparent pixels, not a game background. Preview outputs are generated under target/ and are not source assets.

Computer Use app/window discovery failed twice with `failed to launch codex app-server ... (os error 3)`. Real mouse/keyboard feel, AI balance, Alt+Tab behavior, multi-monitor/mixed-DPI behavior, Windows 11 and subjective collision feedback have not been manually certified. No player win rate is claimed. Existing native lifecycle and desktop restoration tests passed, but do not replace those interactive checks.

Reproduce with cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test, and cargo build --release. Opt into native tests individually using cargo test --release <test-name> -- --ignored --nocapture --test-threads=1 (native_lifecycle_and_measurements, new_games_render_and_input_measurements, desktop_visibility_restores).
