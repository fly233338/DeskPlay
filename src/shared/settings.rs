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
    pub shortcut: Shortcut,
    pub basketball: bool,
    pub trajectory: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut: Shortcut {
                modifiers: 3,
                key: b'Z' as u32,
            },
            basketball: false,
            trajectory: true,
        }
    }
}
impl Settings {
    pub fn encode(self) -> String {
        format!(
            "modifiers={}\nkey={}\nsource={}\ntrajectory={}\n",
            self.shortcut.modifiers,
            self.shortcut.key,
            if self.basketball {
                "basketball"
            } else {
                "desktop"
            },
            self.trajectory
        )
    }
    pub fn parse(text: &str) -> Option<Self> {
        let mut value = Self::default();
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            let (key, field) = line.split_once('=')?;
            match key.trim() {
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
                _ => return None,
            }
        }
        value.shortcut.valid().then_some(value)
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
}
