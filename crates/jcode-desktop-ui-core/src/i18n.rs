//! Runtime interface language state and the English-keyed translation table.
//!
//! The original English copy stays in the source as the lookup key: callers
//! write `tr("Settings")`, English mode returns the same `&'static str` with
//! no allocation, and Simplified Chinese looks the key up in [`ZH_CN_TABLE`].
//! Unknown keys fall back to the English text, never to an empty string.

use crate::config::Language;

// The active language is process-global in real builds. Tests share one
// process across parallel test threads, so test builds keep the selection
// thread-local: a test that switches to Chinese cannot leak into a sibling
// test asserting English copy. The UI is single-threaded, so one thread still
// observes the same global value the app uses.
#[cfg(not(any(test, feature = "test-support")))]
mod state {
    use super::Language;
    use std::sync::atomic::{AtomicU8, Ordering};

    /// `u8::MAX` means "not initialized yet"; the first read seeds the value
    /// from the persisted desktop configuration, mirroring how `Theme` loads
    /// its preset.
    static ACTIVE_LANGUAGE: AtomicU8 = AtomicU8::new(u8::MAX);

    pub fn get() -> Option<Language> {
        let stored = ACTIVE_LANGUAGE.load(Ordering::Acquire);
        (stored != u8::MAX).then(|| Language::from_index(stored))
    }

    pub fn set(language: Language) {
        ACTIVE_LANGUAGE.store(language.index(), Ordering::Release);
    }
}

#[cfg(any(test, feature = "test-support"))]
mod state {
    use super::Language;
    use std::cell::Cell;

    thread_local! {
        static ACTIVE_LANGUAGE: Cell<Option<Language>> = const { Cell::new(None) };
    }

    pub fn get() -> Option<Language> {
        ACTIVE_LANGUAGE.with(Cell::get)
    }

    pub fn set(language: Language) {
        ACTIVE_LANGUAGE.with(|cell| cell.set(Some(language)));
    }
}

/// The current interface language. The first call initializes the selection
/// from `config.toml`; later calls return the in-memory choice.
pub fn active_language() -> Language {
    state::get().unwrap_or_else(|| {
        let configured = crate::config::get().appearance.language;
        state::set(configured);
        configured
    })
}

/// Switch the interface language for this process. Persistence is the
/// caller's responsibility (`config::persist_language`).
pub fn set_language(language: Language) {
    state::set(language);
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

/// English → Simplified Chinese table. Keys must stay sorted by byte order for
/// the binary search in [`zh_cn`]; `zh_cn_table_is_sorted_and_unique` enforces
/// it. Placeholder counts (`{}`) must match between key and translation.
pub const ZH_CN_TABLE: &[(&str, &str)] = &[
    ("+ Another {} account", "+ 另一个 {} 账号"),
    ("+ new session", "+ 新会话"),
    ("API key", "API 密钥"),
    ("Account connected.", "账号已连接。"),
    ("Account connected. This session now uses it.", "账号已连接。此会话现在使用该账号。"),
    ("Account hidden", "账号已隐藏"),
    ("Account saved on this computer", "账号已保存在此电脑上"),
    ("Accounts", "账号"),
    ("Actions · click to open", "操作 · 点击打开"),
    ("Add SSH host…", "添加 SSH 主机…"),
    ("All", "全部"),
    ("Appending on a new line", "将追加到新行"),
    ("Applets", "小程序"),
    ("Approve access", "批准访问"),
    ("Approve access in your browser, then paste the code it shows.", "请在浏览器中批准访问，然后粘贴页面显示的代码。"),
    ("Approved", "已批准"),
    ("Approved in browser", "已在浏览器中批准"),
    ("Arrow: dependency · Dashed: reports to", "箭头：依赖 · 虚线：汇报关系"),
    ("Ask Jcode about the app", "向 Jcode 询问本应用"),
    ("Attach images, videos (up to 16 MiB), or file paths", "附加图片、视频（最大 16 MiB）或文件路径"),
    ("Authenticating", "正在认证"),
    ("Automatic return is unavailable here. After approving, paste the full localhost address from your browser. It stays private.", "此处无法自动返回。批准后，请粘贴浏览器最终跳转到的完整 localhost 地址。该地址会保密。"),
    ("Back to chat", "返回聊天"),
    ("Back · Esc", "返回 · Esc"),
    ("Background  Alt+B", "后台  Alt+B"),
    ("Branches from HEAD. Uncommitted edits stay put. Enter to create, Esc to cancel.", "从 HEAD 创建分支。未提交的修改会保留。Enter 创建，Esc 取消。"),
    ("Cancel", "取消"),
    ("Cannot display this PDF", "无法显示此 PDF"),
    ("Change", "更改"),
    ("Change review", "变更审阅"),
    ("Changelog", "更新日志"),
    ("Check your email", "请查收邮件"),
    ("Checking for updates…", "正在检查更新…"),
    ("Checking your code…", "正在验证代码…"),
    ("Checking…", "检查中…"),
    ("Choose a model", "选择模型"),
    ("Choose a palette. Changes save automatically.", "选择配色方案，更改会自动保存。"),
    ("Choose model", "选择模型"),
    ("Choose provider", "选择服务商"),
    ("Choose where new sessions start. Changing the default leaves existing sessions alone.", "选择新会话的启动位置。更改默认值不会影响已有会话。"),
    ("Close", "关闭"),
    ("Close selected", "关闭所选"),
    ("Close ×", "关闭 ×"),
    ("Cloud credentials", "云端凭据"),
    ("Collapse", "收起"),
    ("Color palettes are in the Theme tab.", "配色方案位于“主题”标签页。"),
    ("Configured, not connected", "已配置，未连接"),
    ("Connect", "连接"),
    ("Connect account", "连接账号"),
    ("Connect an account", "连接账号"),
    ("Connect another machine", "连接另一台机器"),
    ("Connect via SSH", "通过 SSH 连接"),
    ("Connected", "已连接"),
    ("Connecting", "连接中"),
    ("Connection lost. Reconnecting…", "连接中断，正在重新连接…"),
    ("Connection needs attention", "连接需要处理"),
    ("Context used   ·   Todos:", "已用上下文   ·   待办："),
    ("Copy code", "复制代码"),
    ("Copy diff", "复制差异"),
    ("Copy link", "复制链接"),
    ("Could not open first-run Desktop", "无法打开首次启动的 Desktop"),
    ("Couldn't check", "无法检查"),
    ("Creating a private sign-in link…", "正在创建私密登录链接…"),
    ("Ctrl+Shift+J to stop", "按 Ctrl+Shift+J 停止"),
    ("Current", "当前"),
    ("Current window", "当前窗口"),
    ("Dark Neutral", "深中性"),
    ("Development build", "开发构建"),
    ("Device code: {}", "设备代码：{}"),
    ("Done", "完成"),
    ("Downloading {}…", "正在下载 {}…"),
    ("Drag an account here", "将账号拖到此处"),
    ("English", "English"),
    ("Enter the code below on the sign-in page. This window continues automatically.", "请在登录页面输入下方代码。此窗口会自动继续。"),
    ("Enter to save · Esc to cancel · F2 to rename", "Enter 保存 · Esc 取消 · F2 重命名"),
    ("Esc to close", "按 Esc 关闭"),
    ("Expect bugs. Please report anything that goes wrong.", "可能会遇到问题。如有异常请反馈。"),
    ("F2 rename session · Composer: ↑/↓ history · Ctrl+K/J prompts · Ctrl+W word delete · Alt+B/F word move · Ctrl+U delete to start · Ctrl/Cmd+Z undo · Esc clear", "F2 重命名会话 · 输入框：↑/↓ 历史 · Ctrl+K/J 提示 · Ctrl+W 删除单词 · Alt+B/F 移动单词 · Ctrl+U 删除到行首 · Ctrl/Cmd+Z 撤销 · Esc 清空"),
    ("Files", "文件"),
    ("Finish onboarding", "完成引导"),
    ("Finish sign-in", "完成登录"),
    ("Fit", "适应"),
    ("Folder tabs", "文件夹标签"),
    ("Forest", "森林"),
    ("GETTING STARTED", "快速上手"),
    ("Git history wasn’t included in this build.", "此构建未包含 Git 历史。"),
    ("Glass", "玻璃"),
    ("Graphite", "石墨"),
    ("Hide themes", "隐藏主题"),
    ("Hold {}, then press a key. Or click a row.", "按住 {}，然后按一个键；也可以直接点击一行。"),
    ("Images read by the model and your attachments will appear here.", "模型读取的图片和你的附件会显示在这里。"),
    ("In progress", "进行中"),
    ("Independent yes probabilities, not shares of a total.", "各项为独立的“是”概率，不是总和占比。"),
    ("Inline ×", "内联 ×"),
    ("Jcode Cloud", "Jcode 云端"),
    ("Jcode Desktop", "Jcode Desktop"),
    ("Jcode Desktop is in beta testing", "Jcode Desktop 正在测试中"),
    ("Jcode account", "Jcode 账号"),
    ("Jev routing…", "Jev 正在路由…"),
    ("Key received", "已收到密钥"),
    ("Language · all windows", "语言 · 所有窗口"),
    ("Larger dots carry more tokens · Hover for details", "圆点越大表示 token 越多 · 悬停查看详情"),
    ("Last use unknown", "上次使用时间未知"),
    ("Last used {}", "上次使用于 {}"),
    ("Light Neutral", "浅中性"),
    ("Listening…", "正在聆听…"),
    ("Long line preview: first 4096 characters. Copy diff retains the full line.", "长行预览：仅显示前 4096 个字符。复制差异会保留整行。"),
    ("MCP servers", "MCP 服务器"),
    ("Machines and default new-panel location →", "设备与默认新面板位置 →"),
    ("Manage account", "管理账号"),
    ("Message", "消息"),
    ("Midnight", "午夜"),
    ("Monthly limit", "每月额度"),
    ("Navigate, arrange panels, and adjust your view.", "导航、排列面板并调整视图。"),
    ("New", "新"),
    ("New session destination", "新会话位置"),
    ("No accounts match your search.", "没有匹配搜索的账号。"),
    ("No change content supplied.", "未提供变更内容。"),
    ("No changed lines to preview.", "没有可预览的变更行。"),
    ("No channel update", "渠道无更新"),
    ("No connected accounts", "没有已连接的账号"),
    ("No existing conversations were offered.", "没有提供现有会话。"),
    ("No images in this session yet", "此会话中还没有图片"),
    ("No line content supplied by this tool.", "此工具未提供行内容。"),
    ("No models match", "没有匹配的模型"),
    ("No recorded usage yet", "暂无使用记录"),
    ("No tasks yet. Jcode will populate them as work is planned.", "暂无任务。Jcode 会在规划工作时自动填入。"),
    ("No todos", "没有待办"),
    ("No usage recorded yet", "暂无使用记录"),
    ("Normal", "普通"),
    ("Not signed in", "未登录"),
    ("Ocean", "海洋"),
    ("Off", "关"),
    ("Offered conversations (newest first)", "提供的会话（最新在前）"),
    ("Old", "旧"),
    ("On", "开"),
    ("Open Gmail", "打开 Gmail"),
    ("Open in Gmail", "在 Gmail 中打开"),
    ("Open sign-in page again", "再次打开登录页面"),
    ("Opens a new session with the hints and bundled docs loaded into context.", "打开一个新会话，并将快捷键提示和内置文档加载到上下文中。"),
    ("Optional · Separate from your AI providers", "可选 · 与你的 AI 服务商分开"),
    ("Orchestration", "编排"),
    ("Other models", "其他模型"),
    ("Paper", "纸张"),
    ("Parchment", "羊皮纸"),
    ("Paste API key", "粘贴 API 密钥"),
    ("Paste callback URL instead", "改为粘贴回调地址"),
    ("Paste the code or callback URL", "粘贴代码或回调地址"),
    ("Paste the full address your browser ended on. It stays private.", "粘贴浏览器最终跳转到的完整地址。该地址会保密。"),
    ("Paste your API key", "粘贴你的 API 密钥"),
    ("Pending", "待处理"),
    ("Pick a different model", "选择其他模型"),
    ("Pinch or Ctrl+scroll to zoom · Drag or scroll to pan · Click image to close", "捏合或 Ctrl+滚轮缩放 · 拖动或滚动平移 · 点击图片关闭"),
    ("Play preview", "播放预览"),
    ("Plum", "梅紫"),
    ("Prepare secure sign-in", "准备安全登录"),
    ("Press Super+Enter to start a new session here", "按 Super+Enter 在这里开始新会话"),
    ("Preview", "预览"),
    ("Provider stop reason: {}", "服务商停止原因：{}"),
    ("Pure Black", "纯黑"),
    ("Queue paused · Resume queue", "队列已暂停 · 继续队列"),
    ("Queued · sends when connected", "已排队 · 连接后发送"),
    ("Recorded tool change, not a live working-tree diff.", "记录的工具变更，并非实时工作区差异。"),
    ("Refresh choices", "刷新选项"),
    ("Remote panels start in the remote home. Folder browsing and terminal panels stay local.", "远程面板从远程主目录启动。文件夹浏览和终端面板仍在本地。"),
    ("Remote sessions start in the remote home. Custom remote directories are not configurable yet.", "远程会话从远程主目录启动。暂不支持自定义远程目录。"),
    ("Rename session", "重命名会话"),
    ("Rendering HTML…", "正在渲染 HTML…"),
    ("Rendering PDF page…", "正在渲染 PDF 页面…"),
    ("Report", "汇报"),
    ("Request failed. Retried automatically", "请求失败，已自动重试"),
    ("Request failed. Retrying automatically", "请求失败，正在自动重试"),
    ("Reset", "重置"),
    ("Response interrupted", "回复已中断"),
    ("Response stopped", "回复已停止"),
    ("Response stopped before the tool result was received.", "收到工具结果前回复已停止。"),
    ("Response stopped: error", "回复已停止：错误"),
    ("Response stopped: limit reached", "回复已停止：达到上限"),
    ("Response stopped: provider guardrail", "回复已停止：服务商护栏"),
    ("Response stopped: session crashed", "回复已停止：会话崩溃"),
    ("Restart", "重启"),
    ("Resume session", "恢复会话"),
    ("Retry", "重试"),
    ("Retry connection", "重试连接"),
    ("Retry startup on default machine", "在默认机器上重试启动"),
    ("Return to workspace", "返回工作区"),
    ("Revoke", "撤销授权"),
    ("Rose dawn", "玫瑰晨曦"),
    ("SHORTCUT REFERENCE", "快捷键参考"),
    ("Save", "保存"),
    ("Save key securely", "安全保存密钥"),
    ("Saved", "已保存"),
    ("Saving your API key securely…", "正在安全保存你的 API 密钥…"),
    ("Saving your credentials and testing the connection…", "正在保存凭据并测试连接…"),
    ("Screenshot attached", "已附加截图"),
    ("Scroll to switch", "滚动切换"),
    ("Search accounts…", "搜索账号…"),
    ("Select a remote provider through the model picker. Local sign-ins are not available on this machine.", "请通过模型选择器选择远程服务商。此机器上无法使用本地登录。"),
    ("Select a session to see its details.", "选择一个会话以查看详情。"),
    ("Select provider", "选择服务商"),
    ("Selected", "已选择"),
    ("Selected {}", "选择于 {}"),
    ("Selection time unknown", "选择时间未知"),
    ("Send code", "发送代码"),
    ("Sending code…", "正在发送代码…"),
    ("Sending request", "正在发送请求"),
    ("Sending…", "发送中…"),
    ("Session map · two-finger scroll to pan · pinch open or select a session to return", "会话地图 · 双指滚动平移 · 捏合打开或选择会话返回"),
    ("Set reasoning effort", "设置推理强度"),
    ("Settings", "设置"),
    ("Show account email in sidebar", "在侧边栏显示账号邮箱"),
    ("Show less", "收起"),
    ("Show pressed shortcuts", "显示按下的快捷键"),
    ("Sidebar", "侧边栏"),
    ("Sign in to Jcode", "登录 Jcode"),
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
    ("Starting session · you can type now", "正在启动会话 · 现在可以输入"),
    ("Stop requested by you", "你请求了停止"),
    ("Subscription", "订阅"),
    ("Super+/ or F1 to close", "按 Super+/ 或 F1 关闭"),
    ("Swarm graph", "群体图谱"),
    ("Switch folder", "切换文件夹"),
    ("Switch this session", "切换此会话"),
    ("Test", "测试"),
    ("Test all", "全部测试"),
    ("Testing all…", "正在全部测试…"),
    ("The code stays private and is never sent to chat.", "代码会保密，绝不会发送到聊天中。"),
    ("The response may still be running.", "回复可能仍在运行。"),
    ("The runtime confirmed this response was interrupted.", "运行时已确认此回复被中断。"),
    ("The runtime reports that the response failed. No further details were provided.", "运行时报告此回复失败，未提供更多细节。"),
    ("The runtime reports that the session crashed. No further details were provided.", "运行时报告会话已崩溃，未提供更多细节。"),
    ("Theme", "主题"),
    ("Theme: {}", "主题：{}"),
    ("This applet is no longer running.", "此小程序已停止运行。"),
    ("This month", "本月"),
    ("This panel runs on a remote machine. Ask Jcode to inspect its files in chat. The local file browser is available on local panels.", "此面板运行在远程机器上。请在聊天中让 Jcode 检查其文件；本地文件浏览器仅适用于本地面板。"),
    ("This spends one reset and cannot be undone. It does not buy credits or raise your plan limits.", "这会消耗一次重置且无法撤销，不会购买额度或提高套餐上限。"),
    ("Todos", "待办"),
    ("Todos left in closed sessions. Open the session from the sidebar to continue.", "已关闭会话中还有待办。请从侧边栏打开该会话继续。"),
    ("Transcribed", "已转写"),
    ("Unable to check", "无法检查"),
    ("Unfinished work", "未完成的工作"),
    ("Update", "更新"),
    ("Update failed", "更新失败"),
    ("Update ready", "更新已就绪"),
    ("Update result", "更新结果"),
    ("Updating…", "正在更新…"),
    ("Usage history unavailable", "使用记录不可用"),
    ("Use another email", "使用其他邮箱"),
    ("Use this computer", "使用这台电脑"),
    ("Uses your SSH config and keys. First connect in a terminal to trust the host and set up key access. Jcode must be installed on the remote machine.", "使用你的 SSH 配置和密钥。请先在终端中连接以信任主机并配置密钥访问。远程机器上必须安装 Jcode。"),
    ("Verify", "验证"),
    ("Verifying…", "验证中…"),
    ("Video", "视频"),
    ("Waiting for model", "等待模型"),
    ("Warm neutral", "暖中性"),
    ("Warm studio", "暖工作室"),
    ("We emailed a code to {}", "我们已向 {} 发送验证码"),
    ("We opened the sign-in page in your browser. Approve access there and this step completes automatically.", "我们已在浏览器中打开登录页面。请在浏览器中批准访问，此步骤会自动完成。"),
    ("Web content is blocked until you allow it for this applet.", "在允许此小程序之前，网页内容已被阻止。"),
    ("Welcome to Jcode", "欢迎使用 Jcode"),
    ("Working…", "处理中…"),
    ("Workspace layout", "工作区布局"),
    ("Workspace minimap", "工作区缩略图"),
    ("Workspace shortcuts", "工作区快捷键"),
    ("Workspace {} is empty", "工作区 {} 为空"),
    ("You are all caught up.", "已全部处理完毕。"),
    ("You interrupted this response. Waiting for the runtime to confirm cancellation.", "你中断了此回复，正在等待运行时确认取消。"),
    ("You said", "你说了"),
    ("You're signed in", "你已登录"),
    ("Your key is saved in Jcode's private credential store, never in chat.", "你的密钥保存在 Jcode 的私有凭据存储中，绝不会进入聊天。"),
    ("Your workspace fluency", "你的工作区熟练度"),
    ("accounts", "账号"),
    ("cancel", "取消"),
    ("chat", "聊天"),
    ("close", "关闭"),
    ("copy", "复制"),
    ("email", "邮箱"),
    ("empty file", "空文件"),
    ("files", "文件"),
    ("folder", "文件夹"),
    ("just now", "刚刚"),
    ("learn", "学习"),
    ("learn next", "下一步学习"),
    ("orchestration", "编排"),
    ("prior selection", "次先前选择"),
    ("prior selections", "次先前选择"),
    ("remove ×", "移除 ×"),
    ("todoist", "Todoist"),
    ("todos", "待办"),
    ("tracked turn", "次跟踪回合"),
    ("tracked turns", "次跟踪回合"),
    ("v{} out", "{} 已发布"),
    ("worktree", "工作树"),
    ("{} available", "{} 可用"),
    ("{} plan", "{} 套餐"),
    ("{} released", "{} 已发布"),
    ("{} sessions", "{} 个会话"),
    ("{} {} · {}", "{} {} · {}"),
    ("{} {} · {} · No tracked turns", "{} {} · {} · 无跟踪回合"),
    ("{}d ago", "{} 天前"),
    ("{}h ago", "{} 小时前"),
    ("{}m ago", "{} 分钟前"),
    ("‹ Back to chat", "‹ 返回聊天"),
    ("↻ refresh", "↻ 刷新"),
    ("⌂  home", "⌂  主目录"),
    ("▣  computer", "▣  计算机"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_passes_through_and_zh_cn_translates_and_falls_back() {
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
        let original = super::active_language();
        super::set_language(Language::English);
        assert_eq!(super::tr_fmt("{} sessions", &["3"]), "3 sessions");
        super::set_language(Language::ZhCn);
        assert_eq!(super::tr_fmt("{} sessions", &["3"]), "3 个会话");
        super::set_language(original);
    }

    #[test]
    fn tr_fmt_leaves_extra_placeholders_and_plain_strings_intact() {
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
