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
    ("+ Another {} account", "+ 另一个 {} 账号"),
    ("+ new session", "+ 新会话"),
    ("Account connected.", "账号已连接。"),
    ("Account connected. This session now uses it.", "账号已连接。此会话现在使用该账号。"),
    ("Account saved on this computer", "账号已保存在此电脑上"),
    ("Accounts", "账号"),
    ("Actions · click to open", "操作 · 点击打开"),
    ("Applets", "小程序"),
    ("Approve access", "批准访问"),
    ("Approve access in your browser, then paste the code it shows.", "请在浏览器中批准访问，然后粘贴页面显示的代码。"),
    ("Approved", "已批准"),
    ("Approved in browser", "已在浏览器中批准"),
    ("Ask Jcode about the app", "向 Jcode 询问本应用"),
    ("Automatic return is unavailable here. After approving, paste the full localhost address from your browser. It stays private.", "此处无法自动返回。批准后，请粘贴浏览器最终跳转到的完整 localhost 地址。该地址会保密。"),
    ("Back to chat", "返回聊天"),
    ("Branches from HEAD. Uncommitted edits stay put. Enter to create, Esc to cancel.", "从 HEAD 创建分支。未提交的修改会保留。Enter 创建，Esc 取消。"),
    ("Cancel", "取消"),
    ("Change", "更改"),
    ("Check your email", "请查收邮件"),
    ("Checking your code…", "正在验证代码…"),
    ("Choose a palette. Changes save automatically.", "选择配色方案，更改会自动保存。"),
    ("Choose provider", "选择服务商"),
    ("Close", "关闭"),
    ("Close selected", "关闭所选"),
    ("Color palettes are in the Theme tab.", "配色方案位于“主题”标签页。"),
    ("Connect", "连接"),
    ("Connect account", "连接账号"),
    ("Connect an account", "连接账号"),
    ("Connected", "已连接"),
    ("Copy code", "复制代码"),
    ("Copy link", "复制链接"),
    ("Creating a private sign-in link…", "正在创建私密登录链接…"),
    ("Current window", "当前窗口"),
    ("Dark Neutral", "深中性"),
    ("Device code: {}", "设备代码：{}"),
    ("Done", "完成"),
    ("Drag an account here", "将账号拖到此处"),
    ("English", "English"),
    ("Enter the code below on the sign-in page. This window continues automatically.", "请在登录页面输入下方代码。此窗口会自动继续。"),
    ("F2 rename session · Composer: ↑/↓ history · Ctrl+K/J prompts · Ctrl+W word delete · Alt+B/F word move · Ctrl+U delete to start · Ctrl/Cmd+Z undo · Esc clear", "F2 重命名会话 · 输入框：↑/↓ 历史 · Ctrl+K/J 提示 · Ctrl+W 删除单词 · Alt+B/F 移动单词 · Ctrl+U 删除到行首 · Ctrl/Cmd+Z 撤销 · Esc 清空"),
    ("Finish onboarding", "完成引导"),
    ("Finish sign-in", "完成登录"),
    ("Folder tabs", "文件夹标签"),
    ("Forest", "森林"),
    ("GETTING STARTED", "快速上手"),
    ("Glass", "玻璃"),
    ("Graphite", "石墨"),
    ("Hide themes", "隐藏主题"),
    ("Hold {}, then press a key. Or click a row.", "按住 {}，然后按一个键；也可以直接点击一行。"),
    ("Jcode Desktop", "Jcode Desktop"),
    ("Jcode account", "Jcode 账号"),
    ("Key received", "已收到密钥"),
    ("Language · all windows", "语言 · 所有窗口"),
    ("Light Neutral", "浅中性"),
    ("Machines and default new-panel location →", "设备与默认新面板位置 →"),
    ("Manage account", "管理账号"),
    ("Midnight", "午夜"),
    ("Navigate, arrange panels, and adjust your view.", "导航、排列面板并调整视图。"),
    ("No accounts match your search.", "没有匹配搜索的账号。"),
    ("No connected accounts", "没有已连接的账号"),
    ("No usage recorded yet", "暂无使用记录"),
    ("Normal", "普通"),
    ("Ocean", "海洋"),
    ("Off", "关"),
    ("On", "开"),
    ("Open Gmail", "打开 Gmail"),
    ("Open sign-in page again", "再次打开登录页面"),
    ("Opens a new session with the hints and bundled docs loaded into context.", "打开一个新会话，并将快捷键提示和内置文档加载到上下文中。"),
    ("Optional · Separate from your AI providers", "可选 · 与你的 AI 服务商分开"),
    ("Paper", "纸张"),
    ("Parchment", "羊皮纸"),
    ("Paste API key", "粘贴 API 密钥"),
    ("Paste callback URL instead", "改为粘贴回调地址"),
    ("Paste the code or callback URL", "粘贴代码或回调地址"),
    ("Paste the full address your browser ended on. It stays private.", "粘贴浏览器最终跳转到的完整地址。该地址会保密。"),
    ("Paste your API key", "粘贴你的 API 密钥"),
    ("Pick a different model", "选择其他模型"),
    ("Play preview", "播放预览"),
    ("Plum", "梅紫"),
    ("Prepare secure sign-in", "准备安全登录"),
    ("Press Super+Enter to start a new session here", "按 Super+Enter 在这里开始新会话"),
    ("Pure Black", "纯黑"),
    ("Revoke", "撤销授权"),
    ("Rose dawn", "玫瑰晨曦"),
    ("SHORTCUT REFERENCE", "快捷键参考"),
    ("Save key securely", "安全保存密钥"),
    ("Saved", "已保存"),
    ("Saving your API key securely…", "正在安全保存你的 API 密钥…"),
    ("Saving your credentials and testing the connection…", "正在保存凭据并测试连接…"),
    ("Scroll to switch", "滚动切换"),
    ("Search accounts…", "搜索账号…"),
    ("Select a remote provider through the model picker. Local sign-ins are not available on this machine.", "请通过模型选择器选择远程服务商。此机器上无法使用本地登录。"),
    ("Select provider", "选择服务商"),
    ("Selected", "已选择"),
    ("Send code", "发送代码"),
    ("Sending code…", "正在发送代码…"),
    ("Sending…", "发送中…"),
    ("Session map · two-finger scroll to pan · pinch open or select a session to return", "会话地图 · 双指滚动平移 · 捏合打开或选择会话返回"),
    ("Settings", "设置"),
    ("Show account email in sidebar", "在侧边栏显示账号邮箱"),
    ("Show pressed shortcuts", "显示按下的快捷键"),
    ("Sidebar", "侧边栏"),
    ("Sign in to {}", "登录到 {}"),
    ("Sign in with email", "使用邮箱登录"),
    ("Sign-in link ready", "登录链接已就绪"),
    ("Signed in", "已登录"),
    ("Signed in as {}", "已登录为 {}"),
    ("Signed in to Jcode", "已登录 Jcode"),
    ("Silver", "银色"),
    ("Slate", "石板"),
    ("Soft cues for messages, attention, errors, finished tasks, and opening or closing panels. Off by default.", "消息、提醒、错误、任务完成以及打开或关闭面板时的轻柔提示音。默认关闭。"),
    ("Sound effects", "声音效果"),
    ("Sounds · all windows", "声音 · 所有窗口"),
    ("Start a new sign-in", "重新开始登录"),
    ("Super+/ or F1 to close", "按 Super+/ 或 F1 关闭"),
    ("Test", "测试"),
    ("Test all", "全部测试"),
    ("Testing all…", "正在全部测试…"),
    ("The code stays private and is never sent to chat.", "代码会保密，绝不会发送到聊天中。"),
    ("Theme", "主题"),
    ("Theme: {}", "主题：{}"),
    ("This panel runs on a remote machine. Ask Jcode to inspect its files in chat. The local file browser is available on local panels.", "此面板运行在远程机器上。请在聊天中让 Jcode 检查其文件；本地文件浏览器仅适用于本地面板。"),
    ("Use another email", "使用其他邮箱"),
    ("Verify", "验证"),
    ("Verifying…", "验证中…"),
    ("Warm neutral", "暖中性"),
    ("Warm studio", "暖工作室"),
    ("We emailed a code to {}", "我们已向 {} 发送验证码"),
    ("We opened the sign-in page in your browser. Approve access there and this step completes automatically.", "我们已在浏览器中打开登录页面。请在浏览器中批准访问，此步骤会自动完成。"),
    ("Welcome to Jcode", "欢迎使用 Jcode"),
    ("Workspace layout", "工作区布局"),
    ("Workspace minimap", "工作区缩略图"),
    ("Workspace shortcuts", "工作区快捷键"),
    ("Workspace {} is empty", "工作区 {} 为空"),
    ("You're signed in", "你已登录"),
    ("Your key is saved in Jcode's private credential store, never in chat.", "你的密钥保存在 Jcode 的私有凭据存储中，绝不会进入聊天。"),
    ("Your workspace fluency", "你的工作区熟练度"),
    ("accounts", "账号"),
    ("cancel", "取消"),
    ("chat", "聊天"),
    ("email", "邮箱"),
    ("files", "文件"),
    ("folder", "文件夹"),
    ("learn", "学习"),
    ("learn next", "下一步学习"),
    ("orchestration", "编排"),
    ("todoist", "Todoist"),
    ("todos", "待办"),
    ("{} sessions", "{} 个会话"),
    ("⌂  home", "⌂  主目录"),
    ("▣  computer", "▣  计算机"),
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
