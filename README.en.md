<div align="center">

<img src="assets/deskplay.png" width="96" height="96" alt="DeskPlay" />

# DeskPlay

### Slacking off. Still slacking off.

Windows desktop **procrastination infrastructure**, built with Rust.

<p>
  <img src="https://img.shields.io/badge/platform-Windows-0078D6?style=for-the-badge&amp;logo=windows&amp;logoColor=white" alt="Windows" />
  <img src="https://img.shields.io/badge/language-Rust-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/status-Active%20Moyu-4CAF50?style=for-the-badge" alt="Active Moyu" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-lightgrey?style=for-the-badge" alt="MIT License" /></a>
</p>

[简体中文](README.md) | English

</div>

---

## 🧬 About

After extensive observation, we discovered that:

- Graduate students waiting for experiment results have vast reserves of untapped procrastination time.
- Interns waiting for assignments lack discreet entertainment options.
- Office workers waiting to clock out routinely experience unusually slow passage of time.
- Traditional distractions come with conspicuous windows, poorly suited to surprise visits from supervisors, managers, and colleagues.
- Computer desktops sit idle for far too long. A tragic waste of sporting facilities.

To address these problems, DeskPlay offers a **low-cost, low-profile, quick-exit solution to being unproductive**.

No need to launch a giant gaming platform or hide a game in a browser tab.

No conspicuous game window. No elaborate setup.

One shortcut to start slacking. One shortcut to get back to work.

---

## 🎮 Gameplay Demos

Six ways to take a break, right on your desktop.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/showcase/basketball.gif" width="480" alt="Basketball: aim, release, and score" />
      <br /><strong>🏀 Basketball</strong>
    </td>
    <td align="center" width="50%">
      <img src="assets/showcase/snooker.gif" width="480" alt="Snooker: aiming and icon-ball collisions" />
      <br /><strong>🎱 Snooker</strong>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/showcase/curling.gif" width="480" alt="Curling: throw, sweep, and approach the house" />
      <br /><strong>🥌 Curling</strong>
    </td>
    <td align="center" width="50%">
      <img src="assets/showcase/stack.gif" width="480" alt="Tetris: move, rotate, drop, and clear rows" />
      <br /><strong>🧩 Tetris</strong>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/showcase/angry-birds.gif" width="480" alt="Angry Birds: launch an icon and topple a building" />
      <br /><strong>🐦 Angry Birds</strong>
    </td>
    <td align="center" width="50%">
      <img src="assets/showcase/hotkey.gif" width="480" alt="Hockey: defend, rebound, and attack" />
      <br /><strong>🏒 Hockey</strong>
    </td>
  </tr>
</table>

---

## ✨ Features

- **Native desktop play**: Your desktop is the playing field, without a separate large game window.
- **Give icons a second job**: Familiar desktop icons become balls, stones, blocks, and buildings.
- **Global hotkeys**: Start or hide a game whenever you need to.
- **Physics simulation**: Gravity, collisions, friction, and rebounds are all part of the fun.
- **Lightweight**: Rust and native Windows APIs, with no large game engine or runtime to install.
- **System tray access**: Quietly stays out of the way until your next break.
- **Real files stay untouched**: Games use virtual copies of icons. They do not delete, move, or modify desktop files or rearrange your actual icons.
- **Local and ready to play**: No account, network connection, or administrator privileges required. Supports Simplified Chinese and English.

---

## 🚀 Quick Start

**Download. Double-click. Take a break. No Rust installation or compilation required.**

1. Open the [Releases page](https://github.com/fly233338/DeskPlay/releases/latest) and download `DeskPlay.exe` from the release assets.
2. Save it in a folder of your choice and double-click it.
3. Choose a game and click **Play**, or use the default shortcut `Ctrl + Alt + Z`.
4. Press `Esc` to return to the desktop. To close DeskPlay completely, choose **Exit** from the system tray menu.

For Windows 10 / 11. After closing the main panel, you can reopen DeskPlay from the system tray.

---

## ⌨️ Controls

| Action | Function |
| --- | --- |
| `Ctrl + Alt + Z` | Default global shortcut: start / hide a game |
| `Esc` | Return to the desktop |
| `Ctrl + Alt + R` | Restart globally |
| `R` | Restart while the game has focus |
| `Ctrl + Alt + Q` | Exit DeskPlay completely |
| System tray menu | Open / play or hide / restart / settings / exit |

The global start / hide shortcut can be changed in Settings. Switching to another application pauses the game; select **Continue** or **Play** to resume.

| Game | Basic controls |
| --- | --- |
| Basketball | Hold an icon, pull backward, and release to throw; right-click to cancel aiming |
| Snooker | Move the mouse to aim, scroll to adjust power, and press Space to shoot |
| Curling | Hold a stone, swipe right, and release; while it moves, hold and rub near the marker ahead to sweep |
| Tetris | `←` `→` to move, `↑` to rotate, `↓` to soft-drop, Space to hard-drop |
| Angry Birds | Pull the bird backward and release; hit targets or building supports |
| Hockey | Drag the left paddle to defend your goal and strike the puck toward the right |

---

## 🛠️ Implementation

DeskPlay is built with:

- Rust and Win32 APIs
- Transparent overlay windows with mouse input enabled as needed
- Windows Shell desktop icon access
- Fixed-timestep physics simulation
- Event-driven rendering with game animation updates scheduled as needed

## 📦 Project Structure

```text
DeskPlay/
├─ assets/                 # Application icon and showcase media
├─ docs/                   # Design notes and validation records
├─ src/
│  ├─ main.rs              # Entry point
│  ├─ app.rs               # Game selection and lifecycle coordination
│  ├─ app/                 # Sessions, settings, and startup coordination
│  ├─ games/               # Rules and simulation for six games
│  ├─ platform/windows/    # Windows integration
│  ├─ shared.rs            # Shared types
│  └─ shared/              # Language, settings, and common utilities
├─ Cargo.toml
├─ LICENSE
├─ README.md
└─ README.en.md
```

---

## 🎯 Our Mission

If DeskPlay has done nothing to improve your productivity, it is working exactly as intended.

Share game ideas through [Issues](https://github.com/fly233338/DeskPlay/issues), and leave a Star if you enjoyed your break ⭐

<div align="center">
  <p>Made with Rust, powered by procrastination.</p>
  <strong>Procrastination is our primary productive force.</strong>
</div>
