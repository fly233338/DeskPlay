// User-facing copy is independent of platform locale detection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    Chinese,
    #[default]
    English,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LanguageChoice {
    #[default]
    System,
    Chinese,
    English,
}
impl LanguageChoice {
    pub fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Chinese => "zh-CN",
            Self::English => "en",
        }
    }
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "system" => Some(Self::System),
            "zh-CN" => Some(Self::Chinese),
            "en" => Some(Self::English),
            _ => None,
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::System => Self::Chinese,
            Self::Chinese => Self::English,
            Self::English => Self::System,
        }
    }
    pub fn label(self, language: Language) -> &'static str {
        match self {
            Self::System => language.text(Text::System),
            Self::Chinese => "简体中文",
            Self::English => "English",
        }
    }
    pub fn resolve(self, system: Language) -> Language {
        match self {
            Self::System => system,
            Self::Chinese => Language::Chinese,
            Self::English => Language::English,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    CommonHelp,
    BasketballHelp,
    SnookerHelp,
    CurlingHelp,
    StackHelp,
    AngryBirdsHelp,
    BasketballName,
    SnookerName,
    CurlingName,
    TetrisName,
    AngryBirdsName,
    HockeyName,
    HockeyHelp,

    Continue,
    Paused,
    NowPlaying,
    StackCleared,
    StartupFailed,
    Play,
    Hide,
    Previous,
    NextGame,
    Settings,
    Close,
    Open,
    Restart,
    Exit,
    Language,
    System,
    Shortcut,
    Save,
    Defaults,
    Aim,
    Penalty,
    Sensitivity,
    Low,
    Normal,
    Difficulty,
    Easy,
    Hard,
    On,
    Off,
    Ready,
    Opening,
    Playing,
    Hidden,
    ShowDesktop,
    StartDesktopFailed,
    StartDesktopTimeout,
    StartGeometryFailed,
    StartProtectionFailed,
    StartRestoreFailed,
    StartRenderFailed,
    StartCancelled,
    StartTimerFailed,
    MouseUnavailable,
    SettingsUnavailable,
    SaveFailed,
    ShortcutInUse,
    PressKeys,
    ShortcutHint,
    Reserved,
    TrayNotice,
    BasketballHint,
    SnookerHint,
    CurlingHint,
    StackHint,
    AngryBirdsHint,
    HotkeyHint,
    Score,
    NextPiece,
    StackPaused,
    StackOver,
    AngryBirdsProgress,
    CurlingProgress,
    CurlingFinished,
    HockeyScore,
    YourServe,
    ComputerServe,
    YouWin,
    ComputerWins,
    Draw,
    AnyColour,
    Red,
}
impl Language {
    pub fn game_name(self, name: &'static str) -> &'static str {
        let key = match name {
            "Basketball" => Text::BasketballName,
            "Snooker" => Text::SnookerName,
            "Curling" => Text::CurlingName,
            "Tetris" => Text::TetrisName,
            "Angry Birds" => Text::AngryBirdsName,
            "Hockey" => Text::HockeyName,
            _ => return name,
        };
        self.text(key)
    }
    pub fn text(self, key: Text) -> &'static str {
        let (zh, en) = match key {
            Text::BasketballName => ("篮球", "Basketball"),
            Text::SnookerName => ("斯诺克", "Snooker"),
            Text::CurlingName => ("冰壶", "Curling"),
            Text::TetrisName => ("俄罗斯方块", "Tetris"),
            Text::AngryBirdsName => ("愤怒的小鸟", "Angry Birds"),
            Text::HockeyName => ("曲棍球", "Hockey"),
            Text::CommonHelp => (
                "Esc 返回桌面；R 或 Ctrl+Alt+R 重新开始。暂停保留当前进度，隐藏会撤回未完成的操作。真实桌面图标和文件不会移动。",
                "Esc returns to the desktop; R or Ctrl+Alt+R restarts. Pause preserves progress; hiding rolls back an unfinished action. Real desktop icons and files never move.",
            ),
            Text::BasketballHelp => (
                "按住图标向后拉，松手投篮。球从篮筐两个图标之间向下穿过得 2 分。每球结束后，篮架与起点重新随机。双击并按住第二次可移动待投图标。右键取消瞄准。",
                "Drag the icon backward and release to throw. A downward crossing between the rim icons scores 2. Each completed throw randomizes the hoop and launch point. Double-click and hold the second press to move the waiting ball. Right-click cancels aiming.",
            ),
            Text::SnookerHelp => (
                "移动鼠标瞄准，滚轮调力度（默认 50%），空格出杆。十字是白球首段终点，虚线显示碰撞后的预测路径；小条表示力度。方向键微调瞄准，Shift＋上下调整击球高低。运动中按空格撤回本杆。红球和彩球交替击打，红球打完后按分值清彩球。双击并按住第二次可摆放静止的虚拟球。",
                "Move the mouse to aim, use the wheel for power (50% initially), and press Space to shoot. The cross marks the cue ball’s first-leg endpoint; dashed branches predict rebounds. The small bar shows power. Arrow keys fine-tune aim; Shift+Up/Down adjusts the tip. Space during motion undoes the shot. Alternate reds and colours, then clear colours in value order. Double-click and hold to place a resting virtual ball.",
            ),
            Text::CurlingHelp => (
                "按住冰壶向右滑动，松手投出。冰壶运动时，在前方标记附近按住并来回擦动，可短暂减小摩擦，让它滑得更远；不会加速，也不能推动已停止的冰壶。每局 4 次，越接近靶心分数越高，靶心图标不参与碰撞。",
                "Hold a stone, swipe right and release. While it moves, hold and rub near the marker ahead to briefly reduce friction and extend its travel. Sweeping never adds speed or restarts a stopped stone. Four throws per round; closer to the house center scores more. The center icon has no collision.",
            ),
            Text::StackHelp => (
                "← → 移动，↑ 旋转，↓ 加速下落，空格直接落下。填满一行即可消除，堆到顶部结束。右侧显示下一个方块。",
                "Left/Right move, Up rotates, Down soft-drops, and Space hard-drops. Complete rows to clear them; reaching the top ends the game. The next piece appears on the right.",
            ),
            Text::AngryBirdsHelp => (
                "左侧 Y 形图标弹弓中的是鸟，带绿色小标记的是猪，其余图标组成建筑。有些猪藏在屋顶和梁柱之间，可以打倒支撑，让建筑压住它们。把鸟向后拉，松手发射，虚线提示抛物线。每关 3 次，撞击猪或让建筑倒塌砸中猪，每次发射后固定 3 秒换下一只鸟，并停止剩余物体的运动。清空全部猪立即自动进入下一关，建筑、位置和图标重新随机。三次用完仍未过关时自动刷新建筑和图标，开始新一局。R 可随时主动重开。暂停会暂停计时。",
                "The bird sits in the Y-shaped icon slingshot on the left. Green markers identify pigs; the other icons form buildings. Some pigs shelter between roofs and pillars: topple the supports to bring the building down on them. Pull the bird backward and release; dots preview its arc. Each level has three birds. Hit pigs directly or topple buildings onto them. A new bird is ready three seconds after launch, and remaining motion stops. Clearing all pigs immediately generates the next level with new buildings, positions and icons. After three unsuccessful birds, a new level starts automatically with fresh buildings and icons. R can restart at any time. Pause freezes the countdown.",
            ),
            Text::HockeyHelp => (
                "拖动左侧球拍，守住左侧球门，把冰球打进右侧球门。双方交替发球，共 10 球，进球多者获胜。球门两根图标门柱之间是有效开口，球必须完整越过门线。冰球会持续减速，击打可重新加速。难度控制电脑反应、速度和误差。",
                "Drag the left paddle to defend your goal and strike the puck into the right goal. Serves alternate over ten goals; the higher score wins. The puck must fully cross between the icon posts. It slows continuously; paddle hits add speed. Difficulty controls the computer’s reaction, speed and error.",
            ),

            Text::Continue => ("继续", "Continue"),
            Text::Paused => ("暂停了", "Paused"),
            Text::NowPlaying => ("游戏中：{0}", "Playing: {0}"),
            Text::StackCleared => ("消了 {0} 行 · +{1}", "{0} lines cleared · +{1}"),
            Text::StartupFailed => ("DeskPlay 没能启动：{0}", "DeskPlay could not start: {0}"),
            Text::Play => ("开始游戏", "Play"),
            Text::Hide => ("返回桌面", "Back to desktop"),
            Text::Previous => ("上一个游戏", "Previous game"),
            Text::NextGame => ("下一个游戏", "Next game"),
            Text::Settings => ("设置", "Settings"),
            Text::Close => ("关闭", "Close"),
            Text::Open => ("打开 DeskPlay", "Open DeskPlay"),
            Text::Restart => ("重新开始", "Restart"),
            Text::Exit => ("退出", "Exit"),
            Text::Language => ("语言", "Language"),
            Text::System => ("跟随系统", "Follow system"),
            Text::Shortcut => ("显示／隐藏快捷键", "Show/hide shortcut"),
            Text::Save => ("保存", "Save"),
            Text::Defaults => ("恢复默认", "Restore defaults"),
            Text::Aim => ("瞄准线", "Aim guide"),
            Text::Penalty => ("犯规扣分", "Foul penalty"),
            Text::Sensitivity => ("投掷灵敏度", "Throw sensitivity"),
            Text::Low => ("低", "Low"),
            Text::Normal => ("标准", "Normal"),
            Text::Difficulty => ("电脑难度", "Computer difficulty"),
            Text::Easy => ("简单", "Easy"),
            Text::Hard => ("困难", "Hard"),
            Text::On => ("开", "On"),
            Text::Off => ("关", "Off"),
            Text::Ready => ("准备好了", "Ready"),
            Text::Opening => ("正在打开…", "Opening…"),
            Text::Playing => ("游戏中", "Playing"),
            Text::Hidden => ("已返回桌面", "Back on desktop"),
            Text::ShowDesktop => ("先回到桌面，再开始游戏", "Show the desktop to play"),
            Text::StartDesktopFailed => (
                "无法切换到桌面，已记录诊断",
                "Desktop switch failed; diagnostics saved",
            ),
            Text::StartDesktopTimeout => (
                "桌面未获得焦点，请先返回桌面",
                "Desktop did not gain focus; show the desktop first",
            ),
            Text::StartGeometryFailed => (
                "无法准备游戏窗口，已记录诊断",
                "Game window setup failed; diagnostics saved",
            ),
            Text::StartRestoreFailed => (
                "桌面恢复失败，已保留恢复记录",
                "Desktop restore failed; recovery record retained",
            ),
            Text::StartProtectionFailed => (
                "无法保护桌面图标，已取消启动",
                "Desktop protection failed; start cancelled",
            ),
            Text::StartRenderFailed => (
                "游戏显示失败，已恢复桌面",
                "Game display failed; desktop restored",
            ),
            Text::StartCancelled => ("启动已取消", "Start cancelled"),
            Text::StartTimerFailed => (
                "无法等待桌面就绪，已记录诊断",
                "Desktop readiness timer failed; diagnostics saved",
            ),
            Text::MouseUnavailable => ("暂时无法读取鼠标输入", "Mouse input unavailable"),
            Text::SettingsUnavailable => {
                ("设置没能打开，请重试", "Could not open settings. Try again")
            }
            Text::SaveFailed => (
                "设置没保存成功，请重试",
                "Could not save settings. Try again",
            ),
            Text::ShortcutInUse => ("这个快捷键已被占用", "Shortcut already in use"),
            Text::PressKeys => ("按下你想用的快捷键…", "Press a shortcut…"),
            Text::ShortcutHint => (
                "Ctrl、Alt、Shift 或 Win，加一个按键",
                "Ctrl, Alt, Shift or Win + a key",
            ),
            Text::Reserved => ("{0} 已用于{1}", "{0} is reserved for {1}"),
            Text::TrayNotice => ("DeskPlay 在系统托盘里", "DeskPlay is in the system tray"),
            Text::BasketballHint => ("Mamba out", "Mamba out"),
            Text::SnookerHint => ("147!", "147!"),
            Text::CurlingHint => ("滑，滑，滑", "Slide, slide, slide"),
            Text::StackHint => ("消除", "Clear"),
            Text::AngryBirdsHint => ("拉弓，拆塔", "Pull, launch, topple"),
            Text::HotkeyHint => ("推挡，反弹", "Push, bounce"),
            Text::Score => ("得分 {0}", "Score {0}"),
            Text::NextPiece => ("下一个", "Next"),
            Text::StackPaused => ("暂停了", "Paused"),
            Text::StackOver => ("堆满了", "Game over"),
            Text::AngryBirdsProgress => ("剩余 {0} 次 · 目标 {1}", "Birds {0} · Pigs {1}"),
            Text::CurlingProgress => ("第 {0}/4 次", "Throw {0}/4"),
            Text::CurlingFinished => ("{0} 分", "{0} points"),
            Text::HockeyScore => (
                "你 {0} : {1} 电脑 · 第 {2}/10 球",
                "You {0} : {1} Computer · Ball {2}/10",
            ),
            Text::YourServe => ("你发球", "Your serve"),
            Text::ComputerServe => ("电脑发球", "Computer serve"),
            Text::YouWin => ("你赢了！", "You win!"),
            Text::ComputerWins => ("电脑赢了", "Computer wins"),
            Text::Draw => ("平局", "Draw"),
            Text::AnyColour => ("彩", "Colour"),
            Text::Red => ("红", "Red"),
        };
        match self {
            Self::Chinese => zh,
            Self::English => en,
        }
    }
    pub fn format(self, key: Text, args: &[&dyn std::fmt::Display]) -> String {
        let mut value = self.text(key).to_owned();
        for (index, arg) in args.iter().enumerate() {
            value = value.replace(&format!("{{{index}}}"), &arg.to_string());
        }
        value
    }
}
pub const GAME_NAMES: [&str; 6] = [
    "Basketball",
    "Snooker",
    "Curling",
    "Tetris",
    "Angry Birds",
    "Hockey",
];
pub const GAME_HINTS: [Text; 6] = [
    Text::BasketballHint,
    Text::SnookerHint,
    Text::CurlingHint,
    Text::StackHint,
    Text::AngryBirdsHint,
    Text::HotkeyHint,
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn choices_and_parameters() {
        assert_eq!(
            LanguageChoice::System.resolve(Language::Chinese),
            Language::Chinese
        );
        assert_eq!(
            LanguageChoice::English.resolve(Language::Chinese),
            Language::English
        );
        assert_eq!(Language::Chinese.format(Text::Score, &[&12]), "得分 12");
        assert_eq!(Language::English.format(Text::Score, &[&12]), "Score 12");
        assert_eq!(Language::Chinese.text(Text::BasketballHint), "Mamba out");
    }
    #[test]
    fn game_names_follow_the_selected_language() {
        let chinese = [
            "篮球",
            "斯诺克",
            "冰壶",
            "俄罗斯方块",
            "愤怒的小鸟",
            "曲棍球",
        ];
        for (english, chinese) in GAME_NAMES.into_iter().zip(chinese) {
            assert_eq!(Language::Chinese.game_name(english), chinese);
            assert_eq!(Language::English.game_name(english), english);
        }
        assert_eq!(Language::Chinese.game_name("DeskPlay"), "DeskPlay");
    }
}
