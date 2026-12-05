<div align="center">

<img src="assets/deskplay.png" width="96" height="96" alt="DeskPlay" />

# DeskPlay

### 摸鱼，还是摸鱼。

一个基于 Rust 开发的 Windows 桌面**摸鱼基础设施**。

<p>
  <img src="https://img.shields.io/badge/platform-Windows-0078D6?style=for-the-badge&amp;logo=windows&amp;logoColor=white" alt="Windows" />
  <img src="https://img.shields.io/badge/language-Rust-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/status-Active%20Moyu-4CAF50?style=for-the-badge" alt="Active Moyu" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-lightgrey?style=for-the-badge" alt="MIT License" /></a>
</p>

简体中文 | [English](README.en.md)

</div>

---

## 🧬 项目简介

经过长期观察，我们发现：

- 研究生在等待实验结果时，存在大量未被合理利用的摸鱼时间；
- 实习生在等待任务时，缺乏低暴露风险的娱乐方式；
- 上班族在等待下班时，普遍存在时间流逝过慢的问题；
- 传统摸鱼方式窗口特征过于明显，难以应对导师、领导及同事的随机巡检；
- 电脑桌面长期处于闲置状态，存在严重的场地浪费。

为解决上述问题，DeskPlay 提出了一种**低成本、低存在感、可快速撤离的非生产力解决方案**。

你不需要打开大型游戏平台，也不需要在浏览器里偷偷藏一个游戏标签页。

没有显眼的游戏窗口，没有复杂的启动流程。

一键开摸，一键收工。


---

## 🎮 玩法演示

六种摸鱼方式，直接在桌面开场。

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/showcase/basketball.gif" width="480" alt="篮球：拉动图标瞄准，松手投篮入筐" />
      <br /><strong>🏀 篮球</strong>
    </td>
    <td align="center" width="50%">
      <img src="assets/showcase/snooker.gif" width="480" alt="斯诺克：瞄准、击球与图标球碰撞" />
      <br /><strong>🎱 斯诺克</strong>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/showcase/curling.gif" width="480" alt="冰壶：推出冰壶，擦冰并接近靶心" />
      <br /><strong>🥌 冰壶</strong>
    </td>
    <td align="center" width="50%">
      <img src="assets/showcase/stack.gif" width="480" alt="俄罗斯方块：图标方块移动、旋转、落下并消行" />
      <br /><strong>🧩 俄罗斯方块</strong>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/showcase/angry-birds.gif" width="480" alt="愤怒的小鸟：拉弓发射，撞倒图标建筑" />
      <br /><strong>🐦 愤怒的小鸟</strong>
    </td>
    <td align="center" width="50%">
      <img src="assets/showcase/hotkey.gif" width="480" alt="曲棍球：拖动球拍挡球、反弹与攻门" />
      <br /><strong>🏒 曲棍球</strong>
    </td>
  </tr>
</table>

---

## ✨ 项目特性

- **原生桌面游戏**：没有独立的大型游戏窗口，桌面本身就是游戏场地。
- **图标废物利用**：让熟悉的桌面图标变成球、冰壶、方块和建筑。
- **全局快捷键**：随时开始，随时隐藏，摸鱼不拖泥带水。
- **物理模拟**：重力、碰撞、摩擦、反弹，该有的都有。
- **轻量小巧**：Rust + Windows 原生 API，无需安装大型游戏引擎或运行环境。
- **系统托盘常驻**：平时安静待着，有事一键开摸。
- **不动真实文件**：游戏使用图标的虚拟副本，不删除、不移动、不修改桌面文件，也不改变真实图标布局。
- **本地即开即玩**：无需账号、联网或管理员权限；支持简体中文和英文。

---

## 🚀 快速开始

**下载，双击，开摸。无需安装 Rust，也不需要自己编译。**

1. 前往 [Releases 下载页](https://github.com/fly233338/DeskPlay/releases/latest)，下载附件中的 `DeskPlay.exe`。
2. 将它放到你喜欢的文件夹，双击运行。
3. 选择一个游戏，点击“开始游戏”，或按默认快捷键 `Ctrl + Alt + Z` 开摸。
4. 按 `Esc` 返回桌面；需要完全退出时，在系统托盘菜单中选择“退出”。

适用于 Windows 10 / 11。关闭主面板后，仍可通过系统托盘打开 DeskPlay。



---

## ⌨️ 摸鱼指南

| 操作 | 功能 |
| --- | --- |
| `Ctrl + Alt + Z` | 默认全局快捷键：开始 / 隐藏游戏 |
| `Esc` | 返回桌面 |
| `Ctrl + Alt + R` | 全局重新开始 |
| `R` | 游戏获得焦点时重新开始 |
| `Ctrl + Alt + Q` | 完全退出 DeskPlay |
| 托盘菜单 | 打开 / 开始或隐藏 / 重新开始 / 设置 / 退出 |

开始 / 隐藏的全局快捷键可在设置中修改。切换到其他应用会暂停游戏，返回后点击“继续”或“开始游戏”恢复。

| 游戏 | 基本操作 |
| --- | --- |
| 篮球 | 按住图标向后拉，松手投篮；右键取消瞄准 |
| 斯诺克 | 移动鼠标瞄准，滚轮调整力度，空格出杆 |
| 冰壶 | 按住冰壶向右滑动并松手；运动时在前方标记附近按住来回擦动 |
| 俄罗斯方块 | `←` `→` 移动，`↑` 旋转，`↓` 加速下落，空格直接落下 |
| 愤怒的小鸟 | 按住鸟向后拉，松手发射，撞击目标或建筑支撑 |
| 曲棍球 | 拖动左侧球拍，守住球门并把冰球打向右侧 |

---

## 🛠️ 技术实现

DeskPlay 主要基于以下内容构建：

- Rust 与 Win32 API
- 透明叠加窗口与按需启用的鼠标输入
- Windows Shell 桌面图标读取
- 固定时间步长物理模拟
- 事件驱动渲染，按需更新游戏动画

## 📦 项目结构

```text
DeskPlay/
├─ assets/                 # 应用图标与展示素材
├─ docs/                   # 设计说明与验证记录
├─ src/
│  ├─ main.rs              # 程序入口
│  ├─ app.rs               # 游戏选择与生命周期协调
│  ├─ app/                 # 会话、设置与启动协调
│  ├─ games/               # 六款游戏的规则与模拟
│  ├─ platform/windows/    # Windows 平台实现
│  ├─ shared.rs            # 共享类型
│  └─ shared/              # 语言、设置与通用工具
├─ Cargo.toml
├─ LICENSE
├─ README.md
└─ README.en.md
```

---

## 🎯 项目愿景

如果 DeskPlay 没有帮助你提高工作效率，那说明本项目达到了预期目标。

欢迎通过 [Issues](https://github.com/fly233338/DeskPlay/issues) 提交游戏建议，也欢迎点个 Star ⭐

<div align="center">
  <p>Made with Rust, powered by procrastination.</p>
  <strong>摸鱼是第一生产力。</strong>
</div>
