# Interface validation — 2026-12-05

## Behavior

Game selection is manual only: previous/next clicks or left/right keys request a transition. There is no automatic slideshow or periodic game change. The 240 ms timer exists only while moving between selections. The latest single pending direction is retained; Play/Settings finishes the current transition and discards that pending request. Hidden/minimized panels settle immediately. Windows client-area animation preferences gate visible transitions.

The English display names are Basketball, Snooker, Curling, Stack, Bowling and Hotkey. Basketball's subtitle is Mamba out in both languages. Remaining Chinese subtitles are 147!, 滑，滑，滑, 消除, 保龄球 and 推挡，反弹. Shared language defaults to the Windows UI language, can be overridden, and only changes on successful Save. Old settings without the language key still load.

## Checks and measurements

- Ordinary tests cover cycling, pending-direction coalescing, language selection/persistence/defaults, existing Snooker feedback changing language without changing score, and native measurement/wrapping of Chinese text. Existing gameplay tests remain passing.
- Offscreen previews were rendered in both languages at 100%, 150% and 200% DPI, including the main panel and settings pages with zero, one and two game-specific options. Animation frames at 0/60/120/240 ms and localized game HUDs were also rendered and inspected.
- An explicit native test checks draft cancellation, failed-save rollback, successful immediate application to button text, hidden-panel settling, click queuing, Play during transition and independent panel/game timers. It uses a test-only shortcut instead of the running user's shortcut and never writes real settings.
- Latest release measurement: 120 cached offscreen carousel paints took 79.473 ms wall time and 0.078125 seconds CPU. Settled-panel CPU increased by 0.000000 seconds over a two-second sample at OS accounting resolution. These are API-path measurements, not visible FPS or end-to-end latency.
- Existing native lifecycle test passed: 100 show/capture/hide cycles retained GDI 44 -> 44 and USER 15 -> 15; hidden two-second CPU sample was 0.000000 seconds.
- cargo fmt --check, cargo clippy --all-targets -- -D warnings and cargo test are the ordinary checks. Native tests are opt-in: localized_panel_animation_and_settings and native_lifecycle_and_measurements, with --release -- --ignored --nocapture --test-threads=1.

## Limits and delivery

The Computer Use helper still fails to launch its app-server with OS error 3. Physical mouse/keyboard interaction, perceived animation smoothness, Windows 11 and mixed-monitor DPI changes were not manually certified. Offline DPI layout checks do not replace those interactive checks.

The release build is target/release/deskplay.exe. The project-root DeskPlay.exe is a separate older build and is not automatically overwritten. Exit a running old instance through its tray menu before launching the new build; otherwise single-instance routing opens the old process. The delivery message must state the actual running path and whether the root executable was updated.
