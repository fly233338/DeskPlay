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
    Continue,
    Paused,
    NowPlaying,
    StackCleared,
    StackRule,
    Strike,
    Spare,
    PatternTriangle,
    PatternWide,
    PatternDiamond,
    PatternDiagonal,
    PatternZigzag,
    PatternV,
    PatternColumns,
    PatternSplit,
    PatternDepth,
    PatternAsymmetric,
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
    Object,
    DesktopIcons,
    BasketballObject,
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
    DesktopUnavailable,
    TryPlay,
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
    BowlingHint,
    HotkeyHint,
    Score,
    PlayAgain,
    Escape,
    StackControls,
    NextPiece,
    StackPaused,
    StackOver,
    BowlingControls,
    BowlingProgress,
    BowlingFinished,
    CurlingControls,
    CurlingProgress,
    CurlingFinished,
    HockeyControls,
    HockeyScore,
    YourServe,
    ComputerServe,
    YouWin,
    ComputerWins,
    Draw,
    Target,
    AnyColour,
    Foul,
    FoulPenalty,
    SnookerFinished,
    Red,
    Yellow,
    Green,
    Brown,
    Blue,
    Pink,
    Black,
}
impl Language {
    pub fn text(self, key: Text) -> &'static str {
        let (zh, en) = match key {
            Text::Continue => ("继续", "Continue"),
            Text::Paused => ("暂停了", "Paused"),
            Text::NowPlaying => ("游戏中：{0}", "Playing: {0}"),
            Text::StackCleared => ("消了 {0} 行 · +{1}", "{0} lines cleared · +{1}"),
            Text::StackRule => ("填满一行就能消除", "Fill a row to clear it"),
            Text::Strike => ("全倒了！", "Strike!"),
            Text::Spare => ("补上了！", "Spare!"),
            Text::PatternTriangle => ("三角阵", "Triangle"),
            Text::PatternWide => ("宽三角", "Wide triangle"),
            Text::PatternDiamond => ("菱形", "Diamond"),
            Text::PatternDiagonal => ("斜排", "Diagonal"),
            Text::PatternZigzag => ("之字形", "Zigzag"),
            Text::PatternV => ("V 形", "V formation"),
            Text::PatternColumns => ("双列", "Twin columns"),
            Text::PatternSplit => ("左右分组", "Split groups"),
            Text::PatternDepth => ("前后分组", "Front and back"),
            Text::PatternAsymmetric => ("错落分组", "Asymmetric groups"),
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
            Text::Object => ("用什么投篮", "Throw with"),
            Text::DesktopIcons => ("桌面图标", "Desktop icons"),
            Text::BasketballObject => ("篮球", "Basketball"),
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
            Text::DesktopUnavailable => ("暂时无法打开桌面", "Desktop unavailable"),
            Text::TryPlay => ("再点一次“开始游戏”试试", "Try Play again"),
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
            Text::BowlingHint => ("保龄球", "Bowling"),
            Text::HotkeyHint => ("推挡，反弹", "Push, bounce"),
            Text::Score => ("得分 {0}", "Score {0}"),
            Text::PlayAgain => ("R：再来一局", "R: Play again"),
            Text::Escape => ("Esc：返回桌面", "Esc: Desktop"),
            Text::StackControls => (
                "← → 移动，↑ 旋转，↓ 加速下落，空格直接落下",
                "← → Move · ↑ Rotate · ↓ Soft drop · Space Hard drop",
            ),
            Text::NextPiece => ("下一个", "Next"),
            Text::StackPaused => ("暂停了，点一下方块继续", "Paused · Click a block to resume"),
            Text::StackOver => ("堆满了，按 R 再来一局", "Game over · R to play again"),
            Text::BowlingControls => ("把球往后拉，松手投出去", "Pull the ball back, then release"),
            Text::BowlingProgress => (
                "第 {0}/10 轮 · 第 {1}/2 球 · 得分 {2}",
                "Round {0}/10 · Ball {1}/2 · Score {2}",
            ),
            Text::BowlingFinished => (
                "打完了，{0}/100 分 · R 再来一局",
                "Finished · {0}/100 · R to play again",
            ),
            Text::CurlingControls => (
                "按住往右滑，松手出发；\n按住前面的小标记来回摩擦，可以加速",
                "Swipe right and release.\nHold and rub the marker ahead to speed up",
            ),
            Text::CurlingProgress => ("第 {0}/4 次", "Throw {0}/4"),
            Text::CurlingFinished => (
                "{0} 分 · Ctrl+Alt+R 再来一局",
                "{0} points · Ctrl+Alt+R to play again",
            ),
            Text::HockeyControls => (
                "拖动蓝色滑块，往右打，守住左边",
                "Drag the blue paddle. Attack right, defend left",
            ),
            Text::HockeyScore => (
                "你 {0} : {1} 电脑 · 第 {2}/10 球",
                "You {0} : {1} Computer · Ball {2}/10",
            ),
            Text::YourServe => ("你发球", "Your serve"),
            Text::ComputerServe => ("电脑发球", "Computer serve"),
            Text::YouWin => ("你赢了！", "You win!"),
            Text::ComputerWins => ("电脑赢了", "Computer wins"),
            Text::Draw => ("平局", "Draw"),
            Text::Target => ("目标：{0}", "Target: {0}"),
            Text::AnyColour => ("目标：任意彩球", "Target: Any colour"),
            Text::Foul => ("犯规", "Foul"),
            Text::FoulPenalty => ("犯规，扣 {0} 分", "Foul −{0}"),
            Text::SnookerFinished => ("打完了，按 R 再来一局", "Finished · R to play again"),
            Text::Red => ("红球", "Red"),
            Text::Yellow => ("黄球", "Yellow"),
            Text::Green => ("绿球", "Green"),
            Text::Brown => ("棕球", "Brown"),
            Text::Blue => ("蓝球", "Blue"),
            Text::Pink => ("粉球", "Pink"),
            Text::Black => ("黑球", "Black"),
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
    "Stack",
    "Bowling",
    "Hotkey",
];
pub const GAME_HINTS: [Text; 6] = [
    Text::BasketballHint,
    Text::SnookerHint,
    Text::CurlingHint,
    Text::StackHint,
    Text::BowlingHint,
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
}
