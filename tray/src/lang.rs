//! Picks the interface language from the Windows display language.

use std::sync::OnceLock;
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    TraditionalChinese,
    English,
}

/// Language for platform announcement text, which GPUtw publishes in three languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentLang {
    Chinese,
    Japanese,
    English,
}

/// zh-TW, zh-HK, zh-MO and the neutral zh-Hant.
const TRADITIONAL_CHINESE: [u16; 4] = [0x0404, 0x0C04, 0x1404, 0x7C04];
const PRIMARY_JAPANESE: u16 = 0x11;
const PRIMARY_MASK: u16 = 0x3ff;

pub fn ui_lang_for(langid: u16) -> Lang {
    if TRADITIONAL_CHINESE.contains(&langid) {
        Lang::TraditionalChinese
    } else {
        Lang::English
    }
}

pub fn content_lang_for(langid: u16) -> ContentLang {
    if TRADITIONAL_CHINESE.contains(&langid) {
        ContentLang::Chinese
    } else if langid & PRIMARY_MASK == PRIMARY_JAPANESE {
        ContentLang::Japanese
    } else {
        ContentLang::English
    }
}

/// Forces the interface language for screenshots and tests: `en` or `zh-TW`.
/// It takes effect only inside an isolated test group (`GPUTW_MCP_INSTANCE`), so it is
/// not a setting for everyday use.
pub const OVERRIDE_VARIABLE: &str = "GPUTW_MCP_UI_LANG";

/// The language ID that `GPUTW_MCP_UI_LANG` asks for, when a test group is active.
pub fn override_langid(instance: Option<&str>, value: Option<&str>) -> Option<u16> {
    instance?;
    match value? {
        "en" => Some(0x0409),
        "zh-TW" => Some(0x0404),
        _ => None,
    }
}

fn langid() -> u16 {
    static LANGID: OnceLock<u16> = OnceLock::new();
    *LANGID.get_or_init(|| {
        let instance = crate::instance::current().ok().flatten();
        let value = std::env::var(OVERRIDE_VARIABLE).ok();
        override_langid(instance.as_deref(), value.as_deref())
            .unwrap_or_else(|| unsafe { GetUserDefaultUILanguage() })
    })
}

pub fn ui_lang() -> Lang {
    ui_lang_for(langid())
}

pub fn content_lang() -> ContentLang {
    content_lang_for(langid())
}

impl ContentLang {
    pub fn status_path(self) -> &'static str {
        match self {
            ContentLang::Chinese => "/zh-TW/status",
            ContentLang::Japanese => "/ja/status",
            ContentLang::English => "/en/status",
        }
    }

    /// GPUtw's documentation for AI assistants, on the same site as the status page.
    pub fn key_help_path(self) -> &'static str {
        match self {
            ContentLang::Chinese => "/zh-TW/docs/ai-assistant",
            ContentLang::Japanese => "/ja/docs/ai-assistant",
            ContentLang::English => "/en/docs/ai-assistant",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traditional_chinese_locales_use_chinese() {
        for langid in [0x0404, 0x0C04, 0x1404, 0x7C04] {
            assert_eq!(
                ui_lang_for(langid),
                Lang::TraditionalChinese,
                "{langid:#06x}"
            );
            assert_eq!(
                content_lang_for(langid),
                ContentLang::Chinese,
                "{langid:#06x}"
            );
        }
    }

    #[test]
    fn other_locales_use_english_interface() {
        for langid in [0x0804, 0x1004, 0x0004, 0x0409, 0x0411, 0x0412] {
            assert_eq!(ui_lang_for(langid), Lang::English, "{langid:#06x}");
        }
    }

    #[test]
    fn override_needs_a_test_group() {
        assert_eq!(override_langid(None, Some("zh-TW")), None);
        assert_eq!(override_langid(Some("shots"), None), None);
        assert_eq!(override_langid(Some("shots"), Some("ja")), None);
        assert_eq!(override_langid(Some("shots"), Some("en")), Some(0x0409));
        assert_eq!(override_langid(Some("shots"), Some("zh-TW")), Some(0x0404));
        assert_eq!(
            ui_lang_for(override_langid(Some("shots"), Some("zh-TW")).unwrap()),
            Lang::TraditionalChinese
        );
    }

    #[test]
    fn announcements_follow_japanese_and_fall_back_to_english() {
        assert_eq!(content_lang_for(0x0411), ContentLang::Japanese);
        assert_eq!(content_lang_for(0x0804), ContentLang::English);
        assert_eq!(content_lang_for(0x0409), ContentLang::English);
        assert_eq!(ContentLang::Japanese.status_path(), "/ja/status");
    }
}
