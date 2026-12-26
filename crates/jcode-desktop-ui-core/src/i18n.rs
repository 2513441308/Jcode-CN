//! Runtime interface language state and the English-keyed translation table.
//!
//! The original English copy stays in the source as the lookup key: callers
//! write `tr("Settings")`, English mode returns the same `&'static str` with
//! no allocation, and Simplified Chinese looks the key up in [`ZH_CN_TABLE`].
//! Unknown keys fall back to the English text, never to an empty string.

use std::sync::atomic::{AtomicU8, Ordering};

use crate::config::Language;

/// `u8::MAX` means "not initialized yet"; the first read seeds the value from
/// the persisted desktop configuration, mirroring how `Theme` loads its preset.
static ACTIVE_LANGUAGE: AtomicU8 = AtomicU8::new(u8::MAX);

/// The current interface language. The first call initializes the process-wide
/// selection from `config.toml`; later calls return the in-memory choice.
pub fn active_language() -> Language {
    let stored = ACTIVE_LANGUAGE.load(Ordering::Acquire);
    if stored == u8::MAX {
        let configured = crate::config::get().appearance.language;
        ACTIVE_LANGUAGE.store(configured.index(), Ordering::Release);
        configured
    } else {
        Language::from_index(stored)
    }
}

/// Switch the interface language for this process. Persistence is the
/// caller's responsibility (`config::persist_language`).
pub fn set_language(language: Language) {
    ACTIVE_LANGUAGE.store(language.index(), Ordering::Release);
}

/// Translate an English interface string into the active language.
///
/// English mode returns `en` unchanged, so every existing string stays
/// byte-for-byte identical until the user selects another language.
pub fn tr(en: &'static str) -> &'static str {
    if active_language() == Language::English {
        return en;
    }
    zh_cn(en)
}

/// Translate a template containing `{}` placeholders and substitute `args`
/// in order, mirroring `format!` with positional arguments.
pub fn tr_fmt(template: &'static str, args: &[&str]) -> String {
    let translated = tr(template);
    if !translated.contains("{}") {
        return translated.to_owned();
    }
    let mut out = String::with_capacity(
        translated.len() + args.iter().map(|arg| arg.len()).sum::<usize>(),
    );
    let mut rest = translated;
    for arg in args {
        match rest.split_once("{}") {
            Some((before, after)) => {
                out.push_str(before);
                out.push_str(arg);
                rest = after;
            }
            None => {
                out.push_str(rest);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

fn zh_cn(en: &'static str) -> &'static str {
    ZH_CN_TABLE
        .binary_search_by(|(key, _)| (*key).cmp(en))
        .map(|index| ZH_CN_TABLE[index].1)
        .unwrap_or(en)
}

/// The active language is process-global. Every test that switches it must
/// hold this lock and restore the previous language before returning, or
/// parallel tests observe each other's selection.
#[cfg(any(test, feature = "test-support"))]
pub fn test_language_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// English → Simplified Chinese table. Keys must stay sorted by byte order for
/// the binary search in [`zh_cn`]; `zh_cn_table_is_sorted_and_unique` enforces
/// it. Placeholder counts (`{}`) must match between key and translation.
pub const ZH_CN_TABLE: &[(&str, &str)] = &[
    (
        "Choose a palette. Changes save automatically.",
        "选择配色方案，更改会自动保存。",
    ),
    ("Close", "关闭"),
    ("Color palettes are in the Theme tab.", "配色方案位于“主题”标签页。"),
    ("Connect", "连接"),
    ("Current window", "当前窗口"),
    ("Dark Neutral", "深中性"),
    ("English", "English"),
    ("Folder tabs", "文件夹标签"),
    ("Forest", "森林"),
    ("Glass", "玻璃"),
    ("Graphite", "石墨"),
    ("Language · all windows", "语言 · 所有窗口"),
    ("Light Neutral", "浅中性"),
    (
        "Machines and default new-panel location →",
        "设备与默认新面板位置 →",
    ),
    ("Midnight", "午夜"),
    ("Normal", "普通"),
    ("Ocean", "海洋"),
    ("Off", "关"),
    ("On", "开"),
    ("Paper", "纸张"),
    ("Parchment", "羊皮纸"),
    ("Plum", "梅紫"),
    ("Pure Black", "纯黑"),
    ("Rose dawn", "玫瑰晨曦"),
    ("Settings", "设置"),
    ("Show pressed shortcuts", "显示按下的快捷键"),
    ("Silver", "银色"),
    ("Slate", "石板"),
    ("Theme", "主题"),
    ("Warm neutral", "暖中性"),
    ("Warm studio", "暖工作室"),
    ("Workspace layout", "工作区布局"),
    ("Workspace minimap", "工作区缩略图"),
    ("{} sessions", "{} 个会话"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_passes_through_and_zh_cn_translates_and_falls_back() {
        let _guard = super::test_language_lock();
        let original = super::active_language();
        super::set_language(Language::English);
        assert_eq!(super::tr("Settings"), "Settings");
        super::set_language(Language::ZhCn);
        assert_eq!(super::tr("Settings"), "设置");
        assert_eq!(
            super::tr("A string with no translation"),
            "A string with no translation"
        );
        super::set_language(original);
    }

    #[test]
    fn tr_fmt_substitutes_arguments_in_order() {
        let _guard = super::test_language_lock();
        let original = super::active_language();
        super::set_language(Language::English);
        assert_eq!(super::tr_fmt("{} sessions", &["3"]), "3 sessions");
        super::set_language(Language::ZhCn);
        assert_eq!(super::tr_fmt("{} sessions", &["3"]), "3 个会话");
        super::set_language(original);
    }

    #[test]
    fn tr_fmt_leaves_extra_placeholders_and_plain_strings_intact() {
        let _guard = super::test_language_lock();
        let original = super::active_language();
        super::set_language(Language::English);
        assert_eq!(super::tr_fmt("plain", &["unused"]), "plain");
        assert_eq!(super::tr_fmt("{} and {}", &["one"]), "one and {}");
        assert_eq!(super::tr_fmt("{} and {}", &["one", "two", "three"]), "one and two");
        super::set_language(original);
    }

    #[test]
    fn zh_cn_table_is_sorted_and_unique() {
        for pair in super::ZH_CN_TABLE.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "ZH_CN_TABLE out of order: {:?} then {:?}",
                pair[0].0,
                pair[1].0
            );
        }
        for (en, zh) in super::ZH_CN_TABLE {
            assert!(!zh.is_empty(), "empty translation for {en:?}");
        }
    }

    #[test]
    fn every_zh_cn_entry_keeps_placeholder_count() {
        for (en, zh) in super::ZH_CN_TABLE {
            assert_eq!(
                en.matches("{}").count(),
                zh.matches("{}").count(),
                "placeholders differ for {en:?}"
            );
        }
    }
}
