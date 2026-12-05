use super::language::{Language, LanguageChoice, Text};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}
impl Difficulty {
    pub fn label(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Normal => "Normal",
            Self::Hard => "Hard",
        }
    }
    fn cycle(self) -> Self {
        match self {
            Self::Easy => Self::Normal,
            Self::Normal => Self::Hard,
            Self::Hard => Self::Easy,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub modifiers: u32,
    pub key: u32,
}
impl Shortcut {
    pub fn valid(self) -> bool {
        self.modifiers != 0
            && self.modifiers & !15 == 0
            && ((b'A' as u32..=b'Z' as u32).contains(&self.key)
                || (48..=57).contains(&self.key)
                || (112..=135).contains(&self.key))
    }
    pub fn label(self) -> String {
        let mut parts = Vec::new();
        for (flag, name) in [(2, "Ctrl"), (1, "Alt"), (4, "Shift"), (8, "Win")] {
            if self.modifiers & flag != 0 {
                parts.push(name.to_string());
            }
        }
        parts.push(if (112..=135).contains(&self.key) {
            format!("F{}", self.key - 111)
        } else {
            char::from_u32(self.key).unwrap_or('?').to_string()
        });
        parts.join("+")
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub language: LanguageChoice,
    pub shortcut: Shortcut,
    pub basketball: bool,
    pub trajectory: bool,
    pub snooker_trajectory: bool,
    pub snooker_penalty: bool,
    pub curling_low: bool,
    pub hockey_difficulty: Difficulty,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            language: LanguageChoice::System,
            shortcut: Shortcut {
                modifiers: 3,
                key: b'Z' as u32,
            },
            basketball: false,
            trajectory: true,
            snooker_trajectory: true,
            snooker_penalty: false,
            curling_low: true,
            hockey_difficulty: Difficulty::Normal,
        }
    }
}
impl Settings {
    pub fn encode(self) -> String {
        format!(
            "modifiers={}\nkey={}\nsource={}\ntrajectory={}\nsnooker_trajectory={}\nsnooker_penalty={}\ncurling_low={}\nhockey_difficulty={}\nlanguage={}\n",
            self.shortcut.modifiers,
            self.shortcut.key,
            if self.basketball {
                "basketball"
            } else {
                "desktop"
            },
            self.trajectory,
            self.snooker_trajectory,
            self.snooker_penalty,
            self.curling_low,
            self.hockey_difficulty.label(),
            self.language.key()
        )
    }
    pub fn parse(text: &str) -> Option<Self> {
        let mut value = Self::default();
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            let (key, field) = line.split_once('=')?;
            match key.trim() {
                "language" => value.language = LanguageChoice::parse(field.trim())?,
                "modifiers" => value.shortcut.modifiers = field.trim().parse().ok()?,
                "key" => value.shortcut.key = field.trim().parse().ok()?,
                "source" => {
                    value.basketball = match field.trim() {
                        "basketball" => true,
                        "desktop" => false,
                        _ => return None,
                    }
                }
                "trajectory" => value.trajectory = field.trim().parse().ok()?,
                "snooker_trajectory" => value.snooker_trajectory = field.trim().parse().ok()?,
                "snooker_penalty" => value.snooker_penalty = field.trim().parse().ok()?,
                "curling_low" => value.curling_low = field.trim().parse().ok()?,
                "hockey_difficulty" => {
                    value.hockey_difficulty = match field.trim() {
                        "Easy" => Difficulty::Easy,
                        "Normal" => Difficulty::Normal,
                        "Hard" => Difficulty::Hard,
                        _ => return None,
                    }
                }
                _ => return None,
            }
        }
        value.shortcut.valid().then_some(value)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum SettingOption {
    BasketballObject,
    BasketballAim,
    SnookerAim,
    SnookerPenalty,
    CurlingSensitivity,
    HockeyDifficulty,
}
impl SettingOption {
    pub fn label(self, language: Language) -> &'static str {
        language.text(match self {
            Self::BasketballObject => Text::Object,
            Self::BasketballAim | Self::SnookerAim => Text::Aim,
            Self::SnookerPenalty => Text::Penalty,
            Self::CurlingSensitivity => Text::Sensitivity,
            Self::HockeyDifficulty => Text::Difficulty,
        })
    }
    fn field(self, settings: &mut Settings) -> Option<&mut bool> {
        Some(match self {
            Self::BasketballObject => &mut settings.basketball,
            Self::BasketballAim => &mut settings.trajectory,
            Self::SnookerAim => &mut settings.snooker_trajectory,
            Self::SnookerPenalty => &mut settings.snooker_penalty,
            Self::CurlingSensitivity => &mut settings.curling_low,
            Self::HockeyDifficulty => return None,
        })
    }
    pub fn value(self, mut settings: Settings, language: Language) -> &'static str {
        if let Self::HockeyDifficulty = self {
            return language.text(match settings.hockey_difficulty {
                Difficulty::Easy => Text::Easy,
                Difficulty::Normal => Text::Normal,
                Difficulty::Hard => Text::Hard,
            });
        }
        let enabled = *self.field(&mut settings).unwrap();
        language.text(match self {
            Self::BasketballObject => {
                if enabled {
                    Text::BasketballObject
                } else {
                    Text::DesktopIcons
                }
            }
            Self::CurlingSensitivity => {
                if enabled {
                    Text::Low
                } else {
                    Text::Normal
                }
            }
            _ => {
                if enabled {
                    Text::On
                } else {
                    Text::Off
                }
            }
        })
    }
    pub fn toggle(self, settings: &mut Settings) {
        if let Some(value) = self.field(settings) {
            *value = !*value;
        } else {
            settings.hockey_difficulty = settings.hockey_difficulty.cycle();
        }
    }
    pub fn reset(self, settings: &mut Settings) {
        if let Some(value) = self.field(settings) {
            *value = *self.field(&mut Settings::default()).unwrap();
        } else {
            settings.hockey_difficulty = Difficulty::Normal;
        }
    }
}
#[derive(Clone, Copy)]
pub struct SettingsPage {
    pub title: &'static str,
    pub options: &'static [SettingOption],
}
impl SettingsPage {
    pub fn reset(self, settings: &mut Settings) {
        settings.shortcut = Settings::default().shortcut;
        settings.language = LanguageChoice::System;
        for option in self.options {
            option.reset(settings);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_roundtrip_and_validation() {
        let settings = Settings {
            basketball: true,
            trajectory: false,
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&settings.encode()), Some(settings));
        assert_eq!(Settings::default().shortcut.label(), "Ctrl+Alt+Z");
        for text in [
            "modifiers=0",
            "key=27",
            "source=unknown",
            "trajectory=maybe",
            "broken",
        ] {
            assert!(Settings::parse(text).is_none());
        }
    }
    #[test]
    fn difficulty_cycle_persistence_and_scoped_reset() {
        let mut settings = Settings::default();
        for expected in [Difficulty::Hard, Difficulty::Easy, Difficulty::Normal] {
            SettingOption::HockeyDifficulty.toggle(&mut settings);
            assert_eq!(settings.hockey_difficulty, expected);
            assert_eq!(Settings::parse(&settings.encode()), Some(settings));
        }
        settings.hockey_difficulty = Difficulty::Hard;
        SettingOption::CurlingSensitivity.reset(&mut settings);
        assert_eq!(settings.hockey_difficulty, Difficulty::Hard);
        SettingOption::HockeyDifficulty.reset(&mut settings);
        assert_eq!(settings.hockey_difficulty, Difficulty::Normal);
        assert!(Settings::parse("hockey_difficulty=Impossible").is_none());
    }
    #[test]
    fn language_roundtrip_and_old_configuration() {
        for language in [
            LanguageChoice::System,
            LanguageChoice::Chinese,
            LanguageChoice::English,
        ] {
            let value = Settings {
                language,
                ..Settings::default()
            };
            assert_eq!(Settings::parse(&value.encode()), Some(value));
        }
        assert_eq!(
            Settings::parse("curling_low=false").unwrap().language,
            LanguageChoice::System
        );
        assert!(Settings::parse("language=unknown").is_none());
        let mut settings = Settings {
            language: LanguageChoice::Chinese,
            basketball: true,
            ..Settings::default()
        };
        SettingsPage {
            title: "Stack",
            options: &[],
        }
        .reset(&mut settings);
        assert_eq!(settings.language, LanguageChoice::System);
        assert!(settings.basketball);
    }
    #[test]
    fn existing_values_and_scoped_defaults() {
        let mut settings =
            Settings::parse("modifiers=3\nkey=88\nsource=basketball\ntrajectory=false\n").unwrap();
        assert!(
            settings.basketball
                && !settings.trajectory
                && settings.curling_low
                && settings.snooker_trajectory
                && !settings.snooker_penalty
        );
        let page = SettingsPage {
            title: "Snooker",
            options: &[SettingOption::SnookerAim, SettingOption::SnookerPenalty],
        };
        SettingOption::SnookerAim.toggle(&mut settings);
        SettingOption::SnookerPenalty.toggle(&mut settings);
        settings.curling_low = false;
        page.reset(&mut settings);
        assert!(settings.basketball && !settings.trajectory && !settings.curling_low);
        assert!(settings.snooker_trajectory && !settings.snooker_penalty);
        assert_eq!(settings.shortcut, Settings::default().shortcut);
        assert_eq!(Settings::parse(&settings.encode()), Some(settings));
    }
}
