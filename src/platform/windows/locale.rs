use crate::shared::language::{Language, LanguageChoice};
use std::cell::Cell;
thread_local! {static CURRENT:Cell<Option<Language>>=const {Cell::new(None)};}
pub fn current() -> Language {
    CURRENT
        .with(Cell::get)
        .unwrap_or_else(|| resolve(LanguageChoice::System))
}
fn system_language(id: u16) -> Language {
    if id & 0x3ff == 4 {
        Language::Chinese
    } else {
        Language::English
    }
}
pub fn resolve(choice: LanguageChoice) -> Language {
    // SAFETY: this read-only Win32 query takes no pointers and changes no system state.
    let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    choice.resolve(system_language(id))
}
pub fn apply(choice: LanguageChoice) {
    CURRENT.with(|v| v.set(Some(resolve(choice))));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chinese_ui_variants_and_other_languages() {
        for id in [0x0804, 0x0404, 0x0c04] {
            assert_eq!(system_language(id), Language::Chinese);
        }
        for id in [0x0409, 0x0411, 0] {
            assert_eq!(system_language(id), Language::English);
        }
    }
}
