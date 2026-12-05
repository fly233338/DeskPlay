# Project Overview
**DeskPlay** is a lightweight, open-source collection of desktop toys that turn desktop icons into interactive game objects. Target Windows 10/11 first. Implement **Basketball**, **Snooker**, **Curling**, **Tetris**, **Angry Birds** (愤怒的小鸟 in Chinese), and **Hockey**. Use these plain game names without an `Icon` prefix.

## Workflow
- **Respect project instructions**: Do not modify `AGENTS.md`, skills, or other project instruction files unless explicitly requested by the user. Do not turn task-specific decisions or implementation details into permanent project rules. Preserve established requirements unless the user explicitly changes them.
- **Read as needed**: Read only code and documents relevant to the task. Consult game-specific or architecture documentation when relevant and available.
- **Check current state**: Check the branch, working tree, and existing implementation before editing. Work on the current branch by default; do not switch branches or overwrite uncommitted changes without authorization.
- **Maintain documentation**: Keep global principles and high-level architecture in this file. Add game-specific design documents under `docs/games/` only when their detail warrants separate documentation. Extract a dedicated architecture document only when the project outgrows this file. Define internal interfaces in code rather than maintaining a separate contract document. Routine implementation changes need no documentation updates. Update relevant documentation when stable designs or interfaces change; obtain user approval before making fundamental architecture changes.
- **Use skills as needed**: Consult relevant skills for specialized tasks. Do not duplicate specialized guidance in global instructions.
- **README maintenance**: Modify README files only when explicitly requested by the user. Keep `README.md` (Simplified Chinese, primary) and `README.en.md` synchronized. Preserve the existing structure, visual layout, and humorous tone. Prefer minimal, necessary updates based on the actual implementation.

## Product Principles
- **Icon-first design**: Prefer desktop icons for game objects and targets. Keep auxiliary graphics minimal and align visual dimensions with collision and scoring areas.
- **Preserve the native desktop experience**: Treat the desktop itself as the playground. Preserve the wallpaper and familiar desktop appearance; prefer a minimal, independent overlay over a separate game window or a replacement desktop.
- **Keep it lightweight**: Minimize binary size, memory and CPU usage, startup time, and dependencies. Prefer event-driven rendering; update continuously only during active interaction or animation. Stop unnecessary processing when idle and release game-specific resources when leaving a game.
- **Keep interaction immediate**: Make games easy to enter, play, and exit, with intuitive controls and responsive feedback. Provide a consistent `Esc` action that promptly returns control to the desktop. Avoid unnecessary menus, setup steps, and complex rules.
- **Keep the visual design minimal**: Reuse desktop icon imagery and add only the elements needed for gameplay. Prioritize smooth motion, clear feedback, and polished interactions over decorative effects or additional features.
- **Protect the real desktop**: Treat desktop items as read-only resources and manipulate virtual game objects instead. Do not modify, move, rename, delete, or inadvertently launch real desktop items through gameplay. Do not change the actual icon layout or interfere with normal desktop input when no game is active.
- **Keep the core experience local**: Do not require network access, accounts, administrator privileges, or background services for normal gameplay.

## Architecture and Implementation
- **User-facing language**: Support Simplified Chinese and English throughout the application, following the Windows display language by default (Chinese locales use Simplified Chinese; other locales use English). Maintain paired translations in the shared language module. Keep game names as specified above.
- **Use Rust and native capabilities**: Use Rust and Cargo, with the `windows` crate for Windows native APIs where needed. Prefer native desktop integration, lightweight rendering, and mature components. Select the rendering backend based on implementation needs and measured behavior; do not prescribe a particular backend prematurely. Avoid heavyweight game engines, application frameworks, web runtimes, asynchronous runtimes, and unnecessary dependencies. Implement simple game physics directly when sufficient.
- **Keep native boundaries safe**: Prefer safe Rust. Confine necessary Windows FFI and `unsafe` operations to narrowly scoped platform code, document their safety assumptions, and manage native resource lifetimes explicitly, preferably through RAII. Keep game rules and simulation independent of Windows APIs.
- **Respect responsibility boundaries**: Use a single Cargo package with independently organized game modules and shared application infrastructure. Prefer existing modules whose responsibilities fit the new functionality; avoid overlapping responsibilities and scattered functionality.
- **Define state and resource ownership**: The application owns game activation, shared platform resources, and lifecycle coordination. Each game owns its gameplay state, rules, scoring, and game-specific resources. Keep shared state minimal and avoid duplicating the same facts across application state, game state, and persisted settings. Only one game is active at a time.
- **Share capabilities, not game rules**: Reuse desktop access, overlay management, rendering and input infrastructure, resource caching, and timing or geometry utilities where appropriate. Keep game-specific physics, collision responses, interaction semantics, and scoring within the respective game until concrete reuse justifies extraction.
- **Keep dependencies directional**: The application composes platform services, shared utilities, and games. Games consume common capabilities through narrow interfaces where needed, without depending on one another or managing native desktop integration independently. Platform and shared modules must not depend on individual games.
- **Avoid overengineering**: Add modules, files, interfaces, traits, state, or intermediate layers only when clearly needed. Do not build a general-purpose game engine, plugin system, ECS, or speculative cross-platform abstraction. Establish only the host/game boundary needed by the current implementation; refine it as real games are added. Do not create placeholder implementations for future games.
- **Keep defensive measures proportional**: Add fallbacks, error handling, smoke tests, and other defensive measures only when clearly needed. Prioritize reliable overlay teardown, native resource cleanup, and restoration of normal desktop input. Avoid excessive defensive machinery elsewhere.
- **Fix root causes**: Address root causes instead of layering temporary patches. Follow established design constraints; do not reintroduce rejected approaches unless requirements or explicit decisions change.

### Module Organization
Use the following logical layout as the project grows. Create modules and directories only when needed.

```text
src/
  main.rs                 # Application entry point
  app/                    # Game selection and lifecycle coordination
  platform/
    windows/              # Native desktop access, windows, overlay, and input
  shared/                 # Game-independent helpers and reusable capabilities
  games/
    basketball/           # Basketball physics
    snooker.rs            # Snooker
    curling.rs            # Curling
    blocks.rs             # Falling desktop-icon blocks
    angry_birds.rs        # Bird launches and destructible icon buildings
    goal_hockey.rs        # Paddle-based air hockey and local AI
tests/                    # Integration tests, when needed
```
The application coordinates the active game and platform services. Keep the host/game interface small; introduce lifecycle, input, update, and rendering operations only as needed. Extract further common functionality only when games demonstrate actual reuse.

## Architecture Evolution
- **Maintain one current internal design**: Keep internal interfaces coherent and define them in Rust types and traits where appropriate. Remove obsolete internal interfaces within the task scope. Preserve required compatibility for user-facing behavior and persisted user data.
- **Refactor when needed**: When the architecture no longer fits requirements, redefine module responsibilities and selectively migrate existing capabilities. Do not preserve obsolete designs through compatibility layers or patches.
- **Remove replaced implementations**: After implementing a replacement, remove superseded code, interfaces, configuration, and tests within the change scope once confirmed unused.

## Validation and Delivery
- **Test scope**: Focus tests on core gameplay, module boundaries, and high-risk behavior, especially desktop integration, input handling, physics, and game lifecycle. Use a minimal set of representative tests. Separate tests for every function, file, or routine implementation detail are not required; avoid tightly coupling tests to implementation details.
- **Run tests**: By default, run only necessary core tests and relevant static checks. Validate native desktop behavior on supported Windows environments when needed and available. Report platform-dependent or interactive validation that could not be executed.
- **Quality checks**: Use Cargo tooling, rustfmt, and Clippy. Run relevant checks, fix issues introduced by the change, and retest. For larger changes, consider `cargo fmt --check`, `cargo clippy`, and `cargo test`; for small changes, run only necessary checks. Measure runtime performance when changes materially affect rendering, resource consumption, or desktop interaction; do not present unmeasured targets as verified results.
- **Local executable updates**: Before replacing a running executable, use the existing graceful exit mechanism and verify that the process has exited. Do not force termination or overwrite an in-use executable.
- **Commit and report**: After validation, create a Git commit containing the task-related changes only, unless otherwise instructed. Briefly report changes, validation results, and unresolved issues.
