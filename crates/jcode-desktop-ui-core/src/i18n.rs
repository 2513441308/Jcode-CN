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

/// Like [`tr`], for strings whose lifetime is not `'static` (for example text
/// parsed out of a runtime-formatted message). Found keys return the static
/// table entry; unknown keys return the input unchanged.
pub fn tr_dynamic<'a>(en: &'a str) -> &'a str {
    if active_language() == Language::English {
        return en;
    }
    ZH_CN_TABLE
        .binary_search_by(|(key, _)| (*key).cmp(en))
        .map(|index| ZH_CN_TABLE[index].1)
        .unwrap_or(en)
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
    ("${}/month plan", "${}/月套餐"),
    ("+ Another {} account", "+ 另一个 {} 账号"),
    ("+ new session", "+ 新会话"),
    ("0 banked resets", "0 次已存重置"),
    ("0 banked resets · next in {}", "0 次已存重置 · 下次 {} 后"),
    ("1 reset banked", "已存 1 次重置"),
    ("A quick look at what’s changed in Jcode Desktop.", "快速了解 Jcode Desktop 的更新内容。"),
    ("API key", "API 密钥"),
    ("Account authentication failed. Log in again or choose another model.", "账号认证失败。请重新登录或选择其他模型。"),
    ("Account connected.", "账号已连接。"),
    ("Account connected. This session now uses it.", "账号已连接。此会话现在使用该账号。"),
    ("Account details unavailable", "账号详情不可用"),
    ("Account hidden", "账号已隐藏"),
    ("Account saved on this computer", "账号已保存在此电脑上"),
    ("Accounts", "账号"),
    ("Actions · click to open", "操作 · 点击打开"),
    ("Add Nari credits", "添加 Nari 额度"),
    ("Add SSH host…", "添加 SSH 主机…"),
    ("Alias for /account", "/account 的别名"),
    ("Alias for /cls", "/cls 的别名"),
    ("Alias for /colors", "/colors 的别名"),
    ("Alias for /commit-push", "/commit-push 的别名"),
    ("Alias for /continue", "/continue 的别名"),
    ("Alias for /cut-release", "/cut-release 的别名"),
    ("Alias for /dictate", "/dictate 的别名"),
    ("Alias for /fast-release", "/fast-release 的别名"),
    ("Alias for /fork", "/fork 的别名"),
    ("Alias for /help", "/help 的别名"),
    ("Alias for /keys", "/keys 的别名"),
    ("Alias for /model", "/model 的别名"),
    ("Alias for /productivity", "/productivity 的别名"),
    ("Alias for /provider-test-coverage", "/provider-test-coverage 的别名"),
    ("Alias for /resume", "/resume 的别名"),
    ("Alias for /splitview", "/splitview 的别名"),
    ("Alias for /thinking-display", "/thinking-display 的别名"),
    ("Alias for /todos", "/todos 的别名"),
    ("All", "全部"),
    ("All changes", "全部更新"),
    ("Appending on a new line", "将追加到新行"),
    ("Applets", "小程序"),
    ("Apply failed · proposed changes", "应用失败 · 建议变更"),
    ("Approve access", "批准访问"),
    ("Approve access in your browser, then paste the code it shows.", "请在浏览器中批准访问，然后粘贴页面显示的代码。"),
    ("Approved", "已批准"),
    ("Approved in browser", "已在浏览器中批准"),
    ("Arrow: dependency · Dashed: reports to", "箭头：依赖 · 虚线：汇报关系"),
    ("Ask Jcode about the app", "向 Jcode 询问本应用"),
    ("Ask a side question in the side panel", "在侧边面板中提出一个旁支问题"),
    ("Attach images, videos (up to 16 MiB), or file paths", "附加图片、视频（最大 16 MiB）或文件路径"),
    ("Authenticating", "正在认证"),
    ("Auto-switch", "自动切换"),
    ("Automatic return is unavailable here. After approving, paste the full localhost address from your browser. It stays private.", "此处无法自动返回。批准后，请粘贴浏览器最终跳转到的完整 localhost 地址。该地址会保密。"),
    ("Autonomously improve the repository", "自主改进此仓库"),
    ("Back to chat", "返回聊天"),
    ("Back to chat · Esc", "返回聊天 · Esc"),
    ("Back · Esc", "返回 · Esc"),
    ("Background  Alt+B", "后台  Alt+B"),
    ("Background rebuild and auto reload", "后台重新构建并自动重载"),
    ("Background task", "后台任务"),
    ("Background update and auto reload", "后台更新并自动重载"),
    ("Billing opened in your browser", "已在浏览器中打开账单页面"),
    ("Bookmark session for easy access", "收藏会话以便快速访问"),
    ("Branches from HEAD. Uncommitted edits stay put. Enter to create, Esc to cancel.", "从 HEAD 创建分支。未提交的修改会保留。Enter 创建，Esc 取消。"),
    ("Cache read: {} tokens.", "缓存读取：{} token。"),
    ("Cache write: {} tokens.", "缓存写入：{} token。"),
    ("Cancel", "取消"),
    ("Cancel microphone connection", "取消麦克风连接"),
    ("Cancel the current prompt or operation", "取消当前提示或操作"),
    ("Cancel voice request", "取消语音请求"),
    ("Cannot display this PDF", "无法显示此 PDF"),
    ("Change", "更改"),
    ("Change review", "变更审阅"),
    ("Changelog", "更新日志"),
    ("Check microphone access", "检查麦克风权限"),
    ("Check your email", "请查收邮件"),
    ("Checking for updates…", "正在检查更新…"),
    ("Checking your code…", "正在验证代码…"),
    ("Checking…", "检查中…"),
    ("Checkout not finished yet. Tap a plan to try again.", "结账尚未完成。请再次点击套餐重试。"),
    ("Choose a model", "选择模型"),
    ("Choose a palette. Changes save automatically.", "选择配色方案，更改会自动保存。"),
    ("Choose a plan to subscribe first.", "请先选择要订阅的套餐。"),
    ("Choose model", "选择模型"),
    ("Choose provider", "选择服务商"),
    ("Choose where new sessions start. Changing the default leaves existing sessions alone.", "选择新会话的启动位置。更改默认值不会影响已有会话。"),
    ("Clear conversation history", "清空对话历史"),
    ("Clear the view only, keeping context", "仅清空视图，保留上下文"),
    ("Close", "关闭"),
    ("Close panel", "关闭面板"),
    ("Close review · Esc", "关闭审阅 · Esc"),
    ("Close selected", "关闭所选"),
    ("Close window", "关闭窗口"),
    ("Close ×", "关闭 ×"),
    ("Cloud credentials", "云端凭据"),
    ("Coding agent", "编码代理"),
    ("Collapse", "收起"),
    ("Color palettes are in the Theme tab.", "配色方案位于“主题”标签页。"),
    ("Commit and push my changes", "提交并推送我的更改"),
    ("Compact context", "压缩上下文"),
    ("Compact context into a fresh handoff session", "将上下文压缩到一个全新的交接会话"),
    ("Compacting context", "正在压缩上下文"),
    ("Completed · requested changes", "已完成 · 请求的变更"),
    ("Configure models for agent roles", "为代理角色配置模型"),
    ("Configured, not connected", "已配置，未连接"),
    ("Confirm sign out", "确认退出登录"),
    ("Connect", "连接"),
    ("Connect account", "连接账号"),
    ("Connect an account", "连接账号"),
    ("Connect another machine", "连接另一台机器"),
    ("Connect to a remote machine using system SSH", "使用系统 SSH 连接远程机器"),
    ("Connect via SSH", "通过 SSH 连接"),
    ("Connected", "已连接"),
    ("Connected in {}s", "{} 秒内已连接"),
    ("Connecting", "连接中"),
    ("Connecting…", "正在连接…"),
    ("Connection lost. Reconnecting…", "连接中断，正在重新连接…"),
    ("Connection needs attention", "连接需要处理"),
    ("Context usage is not reported yet.", "尚未报告上下文用量。"),
    ("Context used   ·   Todos:", "已用上下文   ·   待办："),
    ("Context window: {}. Model capacity is an estimate. Usage reflects the latest reported request.", "上下文窗口：{}。模型容量为估算值，用量反映最近一次报告的请求。"),
    ("Continue every interrupted live session that would auto-resume", "继续所有可自动恢复的中断会话"),
    ("Continue the task from where you left off. Do not repeat tool calls or edits that already completed.", "从上次中断处继续任务。不要重复已完成的工具调用或编辑。"),
    ("Copied!", "已复制！"),
    ("Copy", "复制"),
    ("Copy code", "复制代码"),
    ("Copy diff", "复制差异"),
    ("Copy link", "复制链接"),
    ("Copy path", "复制路径"),
    ("Could not open first-run Desktop", "无法打开首次启动的 Desktop"),
    ("Could not reach Jcode. Check your connection.", "无法连接 Jcode。请检查网络。"),
    ("Could not sign out: {}", "退出登录失败：{}"),
    ("Could not start a network request. Please try again.", "无法发起网络请求。请重试。"),
    ("Couldn't check", "无法检查"),
    ("Create a plan-only response as a plan card", "以计划卡片形式生成仅含计划的回复"),
    ("Creating a private sign-in link…", "正在创建私密登录链接…"),
    ("Creating worktree in {}…", "正在 {} 中创建工作树…"),
    ("Ctrl+Shift+J to stop", "按 Ctrl+Shift+J 停止"),
    ("Current", "当前"),
    ("Current window", "当前窗口"),
    ("Cycle or set diff display mode (off/inline/full/pinned/file)", "循环或设置差异显示模式（off/inline/full/pinned/file）"),
    ("Cycle width", "循环宽度"),
    ("Dark Neutral", "深中性"),
    ("Default", "默认"),
    ("Desktop changelog", "Desktop 更新日志"),
    ("Desktop selfdev: commit, push, release, and publish, tracked in a new panel", "Desktop 自开发：提交、推送、发布并在新面板中跟踪进度"),
    ("Details", "详情"),
    ("Development build", "开发构建"),
    ("Device code: {}", "设备代码：{}"),
    ("Dismiss notification", "忽略通知"),
    ("Dismiss or cancel voice request", "忽略或取消语音请求"),
    ("Document the public API", "为公共 API 编写文档"),
    ("Done", "完成"),
    ("Downloading {}…", "正在下载 {}…"),
    ("Drag an account here", "将账号拖到此处"),
    ("Drag to reorder or move between Auto-switch and Manual", "拖动以重新排序，或在“自动切换”和“手动”之间移动"),
    ("Each $10 includes $20 of usage. Pay with Link or a saved card.", "每 $10 包含 $20 用量。可使用 Link 或已保存的银行卡支付。"),
    ("Effort: {}", "推理强度：{}"),
    ("Effort: {} (already {})", "推理强度：{}（已是{}）"),
    ("Email support with diagnostics prefilled", "发送已预填诊断信息的支持邮件"),
    ("English", "English"),
    ("Enter a new branch name.", "请输入新的分支名。"),
    ("Enter the code below on the sign-in page. This window continues automatically.", "请在登录页面输入下方代码。此窗口会自动继续。"),
    ("Enter to save · Esc to cancel · F2 to rename", "Enter 保存 · Esc 取消 · F2 重命名"),
    ("Error details hidden", "错误详情已隐藏"),
    ("Esc to close", "按 Esc 关闭"),
    ("Exit jcode", "退出 jcode"),
    ("Expand", "展开"),
    ("Expect bugs. Please report anything that goes wrong.", "可能会遇到问题。如有异常请反馈。"),
    ("Explain Desktop's built-in terminal setup", "说明 Desktop 内置终端设置"),
    ("Explain how this codebase is structured", "解释此代码库的结构"),
    ("Export a private JSON screenshot debug snapshot", "导出私有 JSON 截图调试快照"),
    ("F2 rename session · Composer: ↑/↓ history · Ctrl+K/J prompts · Ctrl+W word delete · Alt+B/F word move · Ctrl+U delete to start · Ctrl/Cmd+Z undo · Esc clear", "F2 重命名会话 · 输入框：↑/↓ 历史 · Ctrl+K/J 提示 · Ctrl+W 删除单词 · Alt+B/F 移动单词 · Ctrl+U 删除到行首 · Ctrl/Cmd+Z 撤销 · Esc 清空"),
    ("Failed to set effort `{}`: {}", "设置推理强度 `{}` 失败：{}"),
    ("Failed · requested changes", "失败 · 请求的变更"),
    ("Files", "文件"),
    ("Files {}–{} of {}", "第 {}–{} 个文件，共 {} 个"),
    ("Fill / restore", "填满 / 恢复"),
    ("Find bugs in this repo", "找出此仓库中的 bug"),
    ("Find dead code and remove it", "查找并删除无用代码"),
    ("Finish onboarding", "完成引导"),
    ("Finish sign-in", "完成登录"),
    ("Finish the ${}/month plan in your browser. This updates by itself.", "请在浏览器中完成 ${}/月套餐的支付。完成后此处会自动更新。"),
    ("Fit", "适应"),
    ("Fix the failing tests", "修复失败的测试"),
    ("Folder tabs", "文件夹标签"),
    ("Forest", "森林"),
    ("Fork session into a new window (optional prompt)", "将会话分叉到新窗口（可选提示）"),
    ("From {}", "来自 {}"),
    ("Full width / restore", "全宽 / 恢复"),
    ("GETTING STARTED", "快速上手"),
    ("Generate a shareable usage report + dashboard image", "生成可分享的使用报告和仪表盘图片"),
    ("Git history wasn’t included in this build.", "此构建未包含 Git 历史。"),
    ("Glass", "玻璃"),
    ("Graphite", "石墨"),
    ("Hide full questions and candidates", "隐藏完整问题和候选"),
    ("Hide identifying interface metadata", "隐藏可识别身份的界面元数据"),
    ("Hide sidebar (Ctrl+B)", "隐藏侧边栏 (Ctrl+B)"),
    ("Hide themes", "隐藏主题"),
    ("Highlights", "亮点"),
    ("Hold {}, then press a key. Or click a row.", "按住 {}，然后按一个键；也可以直接点击一行。"),
    ("Image attachment", "图片附件"),
    ("Images read by the model and your attachments will appear here.", "模型读取的图片和你的附件会显示在这里。"),
    ("In progress", "进行中"),
    ("In use", "使用中"),
    ("Included in this build since your last visit.", "自你上次访问以来包含在此构建中的更新。"),
    ("Independent yes probabilities, not shares of a total.", "各项为独立的“是”概率，不是总和占比。"),
    ("Inline ×", "内联 ×"),
    ("Input: {} tokens.", "输入：{} token。"),
    ("Invalid audio · Record a shorter clip", "音频无效 · 请录制更短的片段"),
    ("Jcode Cloud", "Jcode 云端"),
    ("Jcode Desktop", "Jcode Desktop"),
    ("Jcode Desktop is in beta testing", "Jcode Desktop 正在测试中"),
    ("Jcode Desktop {} · Development preview", "Jcode Desktop {} · 开发预览"),
    ("Jcode account", "Jcode 账号"),
    ("Jev context", "Jev 上下文"),
    ("Jev is choosing…", "Jev 正在选择…"),
    ("Jev n/a", "Jev 不适用"),
    ("Jev routing…", "Jev 正在路由…"),
    ("Jev unavailable · Kept in draft", "Jev 不可用 · 已保留在草稿"),
    ("Jev · Choosing a route", "Jev · 正在选择路由"),
    ("Jev · Could not choose", "Jev · 无法选择"),
    ("Jev · Decision", "Jev · 决策"),
    ("Jev …", "Jev …"),
    ("Jev → Quick action · Kept in draft", "Jev → 快捷操作 · 已保留在草稿"),
    ("Jump to ends", "跳到两端"),
    ("Key received", "已收到密钥"),
    ("Language · all windows", "语言 · 所有窗口"),
    ("Larger dots carry more tokens · Hover for details", "圆点越大表示 token 越多 · 悬停查看详情"),
    ("Last use unknown", "上次使用时间未知"),
    ("Last used {}", "上次使用于 {}"),
    ("Latest updates", "最新更新"),
    ("Launch a one-shot headed judge session", "启动一次性有界评审会话"),
    ("Launch a one-shot headed review session", "启动一次性有界审阅会话"),
    ("Launch a subagent manually", "手动启动子代理"),
    ("Legacy alias for /initiatives", "/initiatives 的旧别名"),
    ("Light Neutral", "浅中性"),
    ("List Desktop keybindings and contexts (/keys refresh to refresh the list)", "列出 Desktop 键位绑定和上下文（/keys refresh 刷新列表）"),
    ("List or change Desktop color themes", "列出或更改 Desktop 配色主题"),
    ("List or switch models", "列出或切换模型"),
    ("List registered Desktop hotkeys and contexts", "列出已注册的 Desktop 快捷键和上下文"),
    ("Listening", "正在聆听"),
    ("Listening…", "正在聆听…"),
    ("Loading Todoist…", "正在加载 Todoist…"),
    ("Loading account…", "正在加载账号…"),
    ("Loading providers…", "正在加载服务商…"),
    ("Log in", "登录"),
    ("Log out of a provider", "退出服务商登录"),
    ("Login to a provider", "登录服务商"),
    ("Long line preview: first 4096 characters. Copy diff retains the full line.", "长行预览：仅显示前 4096 个字符。复制差异会保留整行。"),
    ("MCP servers", "MCP 服务器"),
    ("Machines and default new-panel location →", "设备与默认新面板位置 →"),
    ("Main checkout", "主检出"),
    ("Make logical commits from current changes", "根据当前变更创建逻辑提交"),
    ("Make logical commits from current changes, then push", "根据当前变更创建逻辑提交并推送"),
    ("Make the error messages clearer", "让错误消息更清晰"),
    ("Manage account", "管理账号"),
    ("Manage live sessions (working vs ready)", "管理活动会话（工作中与就绪）"),
    ("Manual", "手动"),
    ("Mark the current location in the jcode logs", "在 jcode 日志中标记当前位置"),
    ("Measuring…", "测量中…"),
    ("Message", "消息"),
    ("Midnight", "午夜"),
    ("Mirror the current chat in the side panel", "在侧边面板中镜像当前聊天"),
    ("Monthly limit", "每月额度"),
    ("Monthly limit set to ${}", "每月限额已设为 ${}"),
    ("Move to end", "移到末端"),
    ("Move to strip", "移到条带"),
    ("Nari rejected the session", "Nari 拒绝了该会话"),
    ("Nari unreachable · Check connection", "Nari 无法连接 · 请检查网络"),
    ("Navigate, arrange panels, and adjust your view.", "导航、排列面板并调整视图。"),
    ("Never switched to automatically. Used only when you pick it.", "不会被自动切换。仅在你手动选择时使用。"),
    ("New", "新"),
    ("New branch name, e.g. feature/search", "新分支名，例如 feature/search"),
    ("New conversation", "新会话"),
    ("New session", "新会话"),
    ("New session destination", "新会话位置"),
    ("New thread in the default directory", "在默认目录中新建线程"),
    ("New thread in this project", "在此项目中新建线程"),
    ("New thread on this branch", "在此分支上新建线程"),
    ("New worktree in {}", "在 {} 中新建工作树"),
    ("New worktree: start a branch in its own checkout", "新建工作树：在独立检出中开始分支"),
    ("Next conversation", "下一个会话"),
    ("Niri-style session workspace", "Niri 风格的会话工作区"),
    ("No accounts match your search.", "没有匹配搜索的账号。"),
    ("No billing is set up yet. Choose a plan first.", "尚未设置账单。请先选择套餐。"),
    ("No change content supplied.", "未提供变更内容。"),
    ("No changed lines to preview.", "没有可预览的变更行。"),
    ("No channel update", "渠道无更新"),
    ("No connected accounts", "没有已连接的账号"),
    ("No connected providers. Add a sign-in in Accounts first.", "没有已连接的服务商。请先在“账号”中添加登录。"),
    ("No directory", "无目录"),
    ("No existing conversations were offered.", "没有提供现有会话。"),
    ("No images in this session yet", "此会话中还没有图片"),
    ("No line content supplied by this tool.", "此工具未提供行内容。"),
    ("No matching providers.", "没有匹配的服务商。"),
    ("No matching session · Kept in draft", "没有匹配的会话 · 已保留在草稿"),
    ("No models match", "没有匹配的模型"),
    ("No new changes in this build", "此构建没有新变更"),
    ("No open tasks in this view.", "此视图中没有未完成的任务。"),
    ("No plan yet", "尚无套餐"),
    ("No recorded usage yet", "暂无使用记录"),
    ("No speech detected", "未检测到语音"),
    ("No tasks yet. Jcode will populate them as work is planned.", "暂无任务。Jcode 会在规划工作时自动填入。"),
    ("No todos", "没有待办"),
    ("No usage recorded yet", "暂无使用记录"),
    ("No working directory", "无工作目录"),
    ("No: {}", "否：{}"),
    ("Normal", "普通"),
    ("Not measured", "未测量"),
    ("Not reported", "未报告"),
    ("Not returned", "未返回"),
    ("Not signed in", "未登录"),
    ("Ocean", "海洋"),
    ("Off", "关"),
    ("Offered conversations (newest first)", "提供的会话（最新在前）"),
    ("Old", "旧"),
    ("On", "开"),
    ("Open Catch Up picker", "打开追赶选择器"),
    ("Open Desktop's cross-platform publish tracker", "打开 Desktop 跨平台发布跟踪器"),
    ("Open Desktop's publish tracker with CI-managed platform builds", "打开带有 CI 管理平台构建的 Desktop 发布跟踪器"),
    ("Open Desktop's standard validated publish tracker", "打开 Desktop 标准验证发布跟踪器"),
    ("Open Gmail", "打开 Gmail"),
    ("Open a new self-dev jcode session", "打开新的 jcode 自开发会话"),
    ("Open a project folder", "打开项目文件夹"),
    ("Open an existing conversation", "打开现有会话"),
    ("Open in Gmail", "在 Gmail 中打开"),
    ("Open real first-run Desktop in a separate fresh-profile window (Alt+9)", "在单独的空白配置窗口中打开真实首次启动 Desktop（Alt+9）"),
    ("Open real first-run Desktop with an isolated fresh profile (Alt+9)", "使用隔离的空白配置打开真实首次启动 Desktop（Alt+9）"),
    ("Open session picker", "打开会话选择器"),
    ("Open sign-in page again", "再次打开登录页面"),
    ("Open the active swarm routing prompt in your editor", "在编辑器中打开当前群体路由提示"),
    ("Open the applet component showcase", "打开小程序组件展示"),
    ("Open the combined account picker", "打开综合账号选择器"),
    ("Open the current session transcript file", "打开当前会话记录文件"),
    ("Open this session’s live swarm graph", "打开此会话的实时群体图谱"),
    ("Open: {}", "打开：{}"),
    ("Opening billing…", "正在打开账单页面…"),
    ("Opens Jcode pricing in your browser. Nothing is purchased here.", "在浏览器中打开 Jcode 定价页面，此处不会产生任何购买。"),
    ("Opens a new session with the hints and bundled docs loaded into context.", "打开一个新会话，并将快捷键提示和内置文档加载到上下文中。"),
    ("Optional · Separate from your AI providers", "可选 · 与你的 AI 服务商分开"),
    ("Orchestration", "编排"),
    ("Other models", "其他模型"),
    ("Output: {} tokens.", "输出：{} token。"),
    ("Outside Git", "Git 之外"),
    ("Overview", "概览"),
    ("Panel width", "面板宽度"),
    ("Paper", "纸张"),
    ("Parchment", "羊皮纸"),
    ("Paste API key", "粘贴 API 密钥"),
    ("Paste callback URL instead", "改为粘贴回调地址"),
    ("Paste the code or callback URL", "粘贴代码或回调地址"),
    ("Paste the full address your browser ended on. It stays private.", "粘贴浏览器最终跳转到的完整地址。该地址会保密。"),
    ("Paste your API key", "粘贴你的 API 密钥"),
    ("Payment & invoices ↗", "支付与发票 ↗"),
    ("Pending", "待处理"),
    ("Pick a different model", "选择其他模型"),
    ("Pin session", "固定会话"),
    ("Pinch or Ctrl+scroll to zoom · Drag or scroll to pan · Click image to close", "捏合或 Ctrl+滚轮缩放 · 拖动或滚动平移 · 点击图片关闭"),
    ("Plan · per month", "套餐 · 每月"),
    ("Play preview", "播放预览"),
    ("Plum", "梅紫"),
    ("Poke model to resume with incomplete todos", "轻推模型以继续未完成的待办"),
    ("Prepare secure sign-in", "准备安全登录"),
    ("Press Super+Enter to start a new session here", "按 Super+Enter 在这里开始新会话"),
    ("Preview", "预览"),
    ("Previous 80 lines", "前 80 行"),
    ("Previous conversation", "上一个会话"),
    ("Previous files", "前一批文件"),
    ("Previous panel", "上一个面板"),
    ("Previously {}", "原为 {}"),
    ("Proposed changes", "建议变更"),
    ("Provider stop reason: {}", "服务商停止原因：{}"),
    ("Provider-reported totals for this response across model requests. Input includes cache for OpenAI, but excludes cache reads/writes for Anthropic. Elapsed time includes tool work observed by Desktop.", "服务商报告的本次回复跨模型请求的汇总。OpenAI 的输入包含缓存，Anthropic 的输入不含缓存读写。耗时包含 Desktop 观察到的工具执行时间。"),
    ("Pure Black", "纯黑"),
    ("Question ID: {}", "问题 ID：{}"),
    ("Queue paused · Resume queue", "队列已暂停 · 继续队列"),
    ("Queued · sends when connected", "已排队 · 连接后发送"),
    ("Quick action", "快捷操作"),
    ("Reach this session from another machine", "从另一台机器访问此会话"),
    ("Ready", "就绪"),
    ("Reasoning effort not available for this model", "此模型不支持推理强度"),
    ("Rebuild and hot-reload the Desktop UI", "重新构建并热重载 Desktop UI"),
    ("Record a bounded debug snapshot timeline (JSONL)", "记录有界的调试快照时间线（JSONL）"),
    ("Recorded tool change, not a live working-tree diff.", "记录的工具变更，并非实时工作区差异。"),
    ("Recover when the model cannot continue", "在模型无法继续时恢复"),
    ("Refactor the messiest file here", "重构这里最凌乱的文件"),
    ("Refresh", "刷新"),
    ("Refresh choices", "刷新选项"),
    ("Refresh provider model catalogs", "刷新服务商模型目录"),
    ("Refreshing…", "刷新中…"),
    ("Reload into newest available binary", "重载到最新的可用二进制"),
    ("Remote panels start in the remote home. Folder browsing and terminal panels stay local.", "远程面板从远程主目录启动。文件夹浏览和终端面板仍在本地。"),
    ("Remote sessions start in the remote home. Custom remote directories are not configurable yet.", "远程会话从远程主目录启动。暂不支持自定义远程目录。"),
    ("Remove bookmark from session", "取消收藏会话"),
    ("Rename current session", "重命名当前会话"),
    ("Rename session", "重命名会话"),
    ("Rename session (F2)", "重命名会话 (F2)"),
    ("Rendering HTML…", "正在渲染 HTML…"),
    ("Rendering PDF page…", "正在渲染 PDF 页面…"),
    ("Reorder panel", "重排面板"),
    ("Report", "汇报"),
    ("Request a graceful server binary reload", "请求优雅重载服务器二进制"),
    ("Request failed. Retried automatically", "请求失败，已自动重试"),
    ("Request failed. Retrying automatically", "请求失败，正在自动重试"),
    ("Reset", "重置"),
    ("Reset availability unavailable", "重置状态不可用"),
    ("Resets in {}", "{} 后重置"),
    ("Resets not eligible", "不符合重置条件"),
    ("Resets {}", "{} 重置"),
    ("Resets {} · {} credit left", "{} 重置 · 剩余 {} 额度"),
    ("Resize panel", "调整面板大小"),
    ("Responding", "回复中"),
    ("Response interrupted", "回复已中断"),
    ("Response stopped", "回复已停止"),
    ("Response stopped before the tool result was received.", "收到工具结果前回复已停止。"),
    ("Response stopped: error", "回复已停止：错误"),
    ("Response stopped: limit reached", "回复已停止：达到上限"),
    ("Response stopped: provider guardrail", "回复已停止：服务商护栏"),
    ("Response stopped: session crashed", "回复已停止：会话崩溃"),
    ("Response too large · Try a shorter clip", "响应过大 · 请尝试更短的片段"),
    ("Restart", "重启"),
    ("Restart the server and every Desktop window, restoring all windows and sessions", "重启服务器和所有 Desktop 窗口，恢复所有窗口和会话"),
    ("Restart with current binary", "使用当前二进制重启"),
    ("Resume", "继续"),
    ("Resume session", "恢复会话"),
    ("Retry", "重试"),
    ("Retry connection", "重试连接"),
    ("Retry startup on default machine", "在默认机器上重试启动"),
    ("Return to the previous Catch Up session", "返回上一个追赶会话"),
    ("Return to workspace", "返回工作区"),
    ("Review a banked usage reset. Nothing is spent until you confirm.", "查看已存储的用量重置。确认之前不会消耗任何内容。"),
    ("Review and confirm an OpenAI or Claude usage limit reset", "查看并确认 OpenAI 或 Claude 用量限额重置"),
    ("Review my uncommitted changes", "审阅我未提交的更改"),
    ("Revoke", "撤销授权"),
    ("Rewind conversation to previous message", "将对话回退到上一条消息"),
    ("Rose dawn", "玫瑰晨曦"),
    ("Rows {}–{} of {}", "第 {}–{} 行，共 {} 行"),
    ("Run a safe refactor loop", "运行安全重构循环"),
    ("Run a supervised overnight coordinator", "运行受监督的夜间协调器"),
    ("Run configured external dictation command", "运行已配置的外部听写命令"),
    ("Running on {}", "运行于 {}"),
    ("Running on {} · {}", "运行于 {} · {}"),
    ("Running tools", "正在运行工具"),
    ("Running · proposed changes", "运行中 · 建议变更"),
    ("SHORTCUT REFERENCE", "快捷键参考"),
    ("Save", "保存"),
    ("Save key securely", "安全保存密钥"),
    ("Saved", "已保存"),
    ("Saving your API key securely…", "正在安全保存你的 API 密钥…"),
    ("Saving your credentials and testing the connection…", "正在保存凭据并测试连接…"),
    ("Screenshot attached", "已附加截图"),
    ("Scroll to switch", "滚动切换"),
    ("Search accounts…", "搜索账号…"),
    ("Secret premium-mode command", "高级模式秘密命令"),
    ("Secret premium-mode status command", "高级模式秘密状态命令"),
    ("See all changes", "查看全部更新"),
    ("See all changes · {} more", "查看全部更新 · 还有 {} 条"),
    ("Select a remote provider through the model picker. Local sign-ins are not available on this machine.", "请通过模型选择器选择远程服务商。此机器上无法使用本地登录。"),
    ("Select a session to see its details.", "选择一个会话以查看详情。"),
    ("Select provider", "选择服务商"),
    ("Selected", "已选择"),
    ("Selected {}", "选择于 {}"),
    ("Selection time unknown", "选择时间未知"),
    ("Send code", "发送代码"),
    ("Send feedback about jcode", "发送关于 jcode 的反馈"),
    ("Sending code…", "正在发送代码…"),
    ("Sending request", "正在发送请求"),
    ("Sending…", "发送中…"),
    ("Session images", "会话图片"),
    ("Session map · two-finger scroll to pan · pinch open or select a session to return", "会话地图 · 双指滚动平移 · 捏合打开或选择会话返回"),
    ("Session reset ready", "会话重置已就绪"),
    ("Session: {}", "会话：{}"),
    ("Set a valid Nari API key", "请设置有效的 Nari API 密钥"),
    ("Set reasoning effort", "设置推理强度"),
    ("Set reasoning effort (none/minimal/low/medium/high/xhigh/max)", "设置推理强度（none/minimal/low/medium/high/xhigh/max）"),
    ("Settings", "设置"),
    ("Shortcut", "快捷键"),
    ("Show account email in sidebar", "在侧边栏显示账号邮箱"),
    ("Show authentication status", "显示认证状态"),
    ("Show cache stats or set cache TTL", "显示缓存统计或设置缓存 TTL"),
    ("Show connected provider usage limits", "显示已连接服务商的用量限额"),
    ("Show current session goals and explain retired legacy initiatives", "显示当前会话目标并说明已停用的旧版计划"),
    ("Show current version", "显示当前版本"),
    ("Show full questions and candidates", "显示完整问题和候选"),
    ("Show git status for the session working directory", "显示会话工作目录的 git 状态"),
    ("Show help and keyboard shortcuts", "显示帮助和键盘快捷键"),
    ("Show jcode subscription status", "显示 jcode 订阅状态"),
    ("Show less", "收起"),
    ("Show live-test evidence for the current provider/model", "显示当前服务商/模型的实测证据"),
    ("Show loaded skills and jcode-endorsed recommendations", "显示已加载的技能和 jcode 推荐"),
    ("Show next 80 lines", "显示后 80 行"),
    ("Show next files", "显示后一批文件"),
    ("Show or change what jcode sends", "显示或更改 jcode 发送的内容"),
    ("Show or edit configuration", "显示或编辑配置"),
    ("Show pressed shortcuts", "显示按下的快捷键"),
    ("Show recent changes in this build", "显示此构建的最近变更"),
    ("Show session info and tokens", "显示会话信息和 token 数"),
    ("Show sidebar (Ctrl+B)", "显示侧边栏 (Ctrl+B)"),
    ("Show the full session context snapshot", "显示完整会话上下文快照"),
    ("Show the latest tool context in the side panel", "在侧边面板中显示最新工具上下文"),
    ("Show the session todo list as a card in the chat", "在聊天中以卡片形式显示会话待办列表"),
    ("Show/change connection transport", "显示/更改连接传输方式"),
    ("Show/change default text alignment", "显示/更改默认文本对齐方式"),
    ("Show/change subagent model policy", "显示/更改子代理模型策略"),
    ("Show/hide the model's thinking text (off/full/current)", "显示/隐藏模型的思考文本（off/full/current）"),
    ("Show/toggle automatic end-of-turn judging", "显示/切换回合结束自动评判"),
    ("Show/toggle automatic end-of-turn review", "显示/切换回合结束自动审阅"),
    ("Show/toggle dimmed technical details on tool rows with an intent", "显示/切换带意图的工具行上的淡色技术详情"),
    ("Show/toggle full agentgrep search output inline in chat", "显示/切换聊天中完整的内联 agentgrep 搜索结果"),
    ("Show/toggle single-line swarm/file-activity notifications", "显示/切换单行群体/文件活动通知"),
    ("Sidebar", "侧边栏"),
    ("Sidebar sections · {}. Click to open or scroll to switch sections.", "侧边栏分区 · {}。点击打开，或滚动切换分区。"),
    ("Sign in again", "重新登录"),
    ("Sign in to Jcode", "登录 Jcode"),
    ("Sign in to {}", "登录到 {}"),
    ("Sign in with email", "使用邮箱登录"),
    ("Sign out", "退出登录"),
    ("Sign-in link ready", "登录链接已就绪"),
    ("Signed in", "已登录"),
    ("Signed in as {}", "已登录为 {}"),
    ("Signed in to Jcode", "已登录 Jcode"),
    ("Signed out of Jcode", "已退出 Jcode 登录"),
    ("Signed out on this computer. The key could not be revoked online.", "已在此电脑上退出登录。密钥无法在线撤销。"),
    ("Signing out…", "正在退出登录…"),
    ("Silver", "银色"),
    ("Slate", "石板"),
    ("Soft cues for messages, attention, errors, finished tasks, and opening or closing panels. Off by default.", "消息、提醒、错误、任务完成以及打开或关闭面板时的轻柔提示音。默认关闭。"),
    ("Sound effects", "声音效果"),
    ("Sounds · all windows", "声音 · 所有窗口"),
    ("Speed up the slowest part of this app", "加速此应用中最慢的部分"),
    ("Split", "并排视图"),
    ("Start a new sign-in", "重新开始登录"),
    ("Start voice", "开始语音"),
    ("Starting fresh session…", "正在启动新会话…"),
    ("Starting session · you can type now", "正在启动会话 · 现在可以输入"),
    ("Stop and send transcription", "停止并发送转写"),
    ("Stop requested by you", "你请求了停止"),
    ("Stop voice", "停止语音"),
    ("Stopped after {}s", "{} 秒后停止"),
    ("Subscription", "订阅"),
    ("Summarize what changed this week", "总结本周的更改"),
    ("Super+/ or F1 to close", "按 Super+/ 或 F1 关闭"),
    ("Swarm graph", "群体图谱"),
    ("Switch folder", "切换文件夹"),
    ("Switch panels", "切换面板"),
    ("Switch strips", "切换条带"),
    ("Switch this session", "切换此会话"),
    ("Switched to ${}/month", "已切换到 ${}/月"),
    ("Switched to ${}/month{}", "已切换到 ${}/月{}"),
    ("Tap ${} again to switch. Your card on file is used from the next bill.", "再次点击 ${} 即可切换。下一期账单将使用你已保存的银行卡。"),
    ("Test", "测试"),
    ("Test all", "全部测试"),
    ("Testing all…", "正在全部测试…"),
    ("That limit is not allowed.", "不允许该限额。"),
    ("The code stays private and is never sent to chat.", "代码会保密，绝不会发送到聊天中。"),
    ("The first account is the default for new sessions. The rest take over in order when one runs out or fails. Drag the ≡ handle or use ↑ ↓ to reorder.", "第一个账号是新会话的默认账号。其余账号会在前一个用完或失败时按顺序接管。拖动 ≡ 手柄或使用 ↑ ↓ 重新排序。"),
    ("The provider couldn't verify model access. Your model hasn't changed. Try again shortly.", "服务商无法验证模型访问权限。你的模型没有变化。请稍后重试。"),
    ("The provider's usage or rate limit was reached. Choose another model or log in to a different account.", "已达到服务商的用量或速率限制。请选择其他模型或登录其他账号。"),
    ("The response may still be running.", "回复可能仍在运行。"),
    ("The runtime confirmed this response was interrupted.", "运行时已确认此回复被中断。"),
    ("The runtime reports that the response failed. No further details were provided.", "运行时报告此回复失败，未提供更多细节。"),
    ("The runtime reports that the session crashed. No further details were provided.", "运行时报告会话已崩溃，未提供更多细节。"),
    ("Theme", "主题"),
    ("Theme: {}", "主题：{}"),
    ("Thinking", "思考中"),
    ("This applet is no longer running.", "此小程序已停止运行。"),
    ("This model is unavailable for the current account. Choose another model.", "当前账号无法使用此模型。请选择其他模型。"),
    ("This month", "本月"),
    ("This panel runs on a remote machine. Ask Jcode to inspect its files in chat. The local file browser is available on local panels.", "此面板运行在远程机器上。请在聊天中让 Jcode 检查其文件；本地文件浏览器仅适用于本地面板。"),
    ("This spends one reset and cannot be undone. It does not buy credits or raise your plan limits.", "这会消耗一次重置且无法撤销，不会购买额度或提高套餐上限。"),
    ("Threads outside any checkout", "不属于任何检出的线程"),
    ("Todos", "待办"),
    ("Todos left in closed sessions. Open the session from the sidebar to continue.", "已关闭会话中还有待办。请从侧边栏打开该会话继续。"),
    ("Toggle fast mode", "切换快速模式"),
    ("Toggle hands-free Jarvis voice mode", "切换免提 Jarvis 语音模式"),
    ("Toggle memory feature", "切换记忆功能"),
    ("Toggle swarm feature", "切换群体功能"),
    ("Toggle visual debug overlay", "切换可视化调试覆盖层"),
    ("Token usage was not reported.", "未报告 token 用量。"),
    ("Total (est.)", "总计（估算）"),
    ("Transcribed", "已转写"),
    ("Transcribing…", "转写中…"),
    ("Transcription", "转写"),
    ("Transcription timed out", "转写超时"),
    ("Triage new GitHub issues and autonomously fix the safe ones", "分拣新的 GitHub issue 并自动修复安全的项"),
    ("Unable to check", "无法检查"),
    ("Unfinished work", "未完成的工作"),
    ("Unified", "统一视图"),
    ("Unknown command: `{}`. Type `/help` for available commands.", "未知命令：`{}`。输入 `/help` 查看可用命令。"),
    ("Unpin session", "取消固定会话"),
    ("Update", "更新"),
    ("Update failed", "更新失败"),
    ("Update ready", "更新已就绪"),
    ("Update result", "更新结果"),
    ("Updating…", "正在更新…"),
    ("Upgrade · per month", "升级 · 每月"),
    ("Usage history unavailable", "使用记录不可用"),
    ("Usage limits unavailable because {}.", "用量限额不可用：{}。"),
    ("Use another email", "使用其他邮箱"),
    ("Use this computer", "使用这台电脑"),
    ("Uses your SSH config and keys. First connect in a terminal to trust the host and set up key access. Jcode must be installed on the remote machine.", "使用你的 SSH 配置和密钥。请先在终端中连接以信任主机并配置密钥访问。远程机器上必须安装 Jcode。"),
    ("Verify", "验证"),
    ("Verify a claim/current changes with layered tests", "用分层测试验证声明/当前变更"),
    ("Verifying…", "验证中…"),
    ("Video", "视频"),
    ("Video attachment · {}", "视频附件 · {}"),
    ("Voice error · Check Desktop log", "语音错误 · 请查看 Desktop 日志"),
    ("Voice not configured", "语音未配置"),
    ("Voice unavailable", "语音不可用"),
    ("Voice unavailable on this plan", "当前套餐不支持语音"),
    ("Waiting for model", "等待模型"),
    ("Waiting for swarm activity", "等待群体活动"),
    ("Waiting to reconnect to this session…", "正在等待重新连接此会话…"),
    ("Waiting…", "等待中…"),
    ("Warm neutral", "暖中性"),
    ("Warm studio", "暖工作室"),
    ("We emailed a code to {}", "我们已向 {} 发送验证码"),
    ("We opened the sign-in page in your browser. Approve access there and this step completes automatically.", "我们已在浏览器中打开登录页面。请在浏览器中批准访问，此步骤会自动完成。"),
    ("Web content is blocked until you allow it for this applet.", "在允许此小程序之前，网页内容已被阻止。"),
    ("Welcome to Jcode", "欢迎使用 Jcode"),
    ("What would you like to work on?", "你想做什么？"),
    ("Why and how to subscribe to jcode", "为什么以及如何订阅 jcode"),
    ("Worked {}", "用时 {}"),
    ("Working", "工作中"),
    ("Working…", "处理中…"),
    ("Workspace layout", "工作区布局"),
    ("Workspace minimap", "工作区缩略图"),
    ("Workspace shortcuts", "工作区快捷键"),
    ("Workspace {} is empty", "工作区 {} 为空"),
    ("Worktree", "工作树"),
    ("Wrap: off ↔", "换行：关 ↔"),
    ("Wrap: on", "换行：开"),
    ("Write tests for the most fragile code", "为最脆弱的代码编写测试"),
    ("Yes: {}", "是：{}"),
    ("You already have a plan. Pick a new one to switch.", "你已有套餐。请选择新套餐进行切换。"),
    ("You are all caught up.", "已全部处理完毕。"),
    ("You are signed out. Sign in to manage your account.", "你已退出登录。请登录后管理账号。"),
    ("You interrupted this response. Waiting for the runtime to confirm cancellation.", "你中断了此回复，正在等待运行时确认取消。"),
    ("You said", "你说了"),
    ("You're on the ${}/month plan", "你当前使用的是 ${}/月套餐"),
    ("You're signed in", "你已登录"),
    ("Your Jcode sign-in has expired.", "你的 Jcode 登录已过期。"),
    ("Your key is saved in Jcode's private credential store, never in chat.", "你的密钥保存在 Jcode 的私有凭据存储中，绝不会进入聊天。"),
    ("Your previous build is outside the included history. Showing recent changes.", "你之前的构建不在包含的历史范围内。以下显示最近的变更。"),
    ("Your workspace fluency", "你的工作区熟练度"),
    ("You’ve already seen these commits. Recent changes are listed below.", "你已看过这些提交。最近变更列在下方。"),
    ("`{}` is a Jcode command, but its {} behavior is not available in Desktop yet.", "`{}` 是 Jcode 命令，但其 {} 行为在 Desktop 中尚不可用。"),
    ("accounts", "账号"),
    ("cancel", "取消"),
    ("change", "项变更"),
    ("changes", "项变更"),
    ("chat", "聊天"),
    ("clicking a panel to focus it", "点击面板来聚焦"),
    ("clicking the new session card", "点击“新会话”卡片"),
    ("close", "关闭"),
    ("close the focused panel", "关闭当前面板"),
    ("copy", "复制"),
    ("cycle the panel width preset", "循环切换面板宽度预设"),
    ("cycling past the width you wanted", "循环过头错过了想要的宽度"),
    ("email", "邮箱"),
    ("empty file", "空文件"),
    ("files", "文件"),
    ("fill the window, then restore", "填满窗口，再恢复"),
    ("flip back to the panel you came from", "回到上一个面板"),
    ("focus the panel left or right", "左右切换面板焦点"),
    ("folder", "文件夹"),
    ("hunting for the strip in the overview", "在概览里寻找条带"),
    ("instead of {}", "而不是{}"),
    ("jump to the first or last panel", "跳到第一个或最后一个面板"),
    ("just now", "刚刚"),
    ("keeping unrelated work on one strip", "把无关工作放在同一条带"),
    ("learn", "学习"),
    ("learn next", "下一步学习"),
    ("leaving finished sessions open", "让已完成的会话一直开着"),
    ("leaving panels where they landed", "让面板留在原位置"),
    ("move between strips", "在条带之间移动"),
    ("navigating back by hand", "手动导航返回"),
    ("open a session right of this one", "在右侧打开新会话"),
    ("orchestration", "编排"),
    ("pressing super-h or super-l repeatedly", "反复按 super-h 或 super-l"),
    ("prior selection", "次先前选择"),
    ("prior selections", "次先前选择"),
    ("reaching for a specific width key", "专门去找某个宽度按键"),
    ("remove ×", "移除 ×"),
    ("reorder the focused panel", "重新排列当前面板"),
    ("see every session at once", "一次查看所有会话"),
    ("send the panel to another strip", "把面板移到另一条带"),
    ("send the panel to the far end", "把面板移到最末端"),
    ("set an exact panel width", "设置精确的面板宽度"),
    ("setting 100% and sizing back by hand", "设成 100% 再手动调回"),
    ("strongest", "最高"),
    ("todoist", "Todoist"),
    ("todos", "待办"),
    ("tool", "个工具"),
    ("tools", "个工具"),
    ("tracked turn", "次跟踪回合"),
    ("tracked turns", "次跟踪回合"),
    ("v{} out", "{} 已发布"),
    ("walking the strips to find a session", "逐条带寻找会话"),
    ("weakest", "最低"),
    ("worktree", "工作树"),
    ("{}\nClick to check for updates", "{}\n点击检查更新"),
    ("{} available", "{} 可用"),
    ("{} is unavailable. Switching to {} would resend about {} input tokens (~{} characters). Choose model to review and confirm a route. No model has been switched.", "{} 不可用。切换到 {} 会重新发送约 {} 个输入 token（约 {} 个字符）。请选择模型查看并确认路由。当前尚未切换任何模型。"),
    ("{} new {}", "{} {}新"),
    ("{} of {}", "{} / {}"),
    ("{} of {} limit", "{} / {} 限额"),
    ("{} plan", "{} 套餐"),
    ("{} released", "{} 已发布"),
    ("{} resets banked", "已存 {} 次重置"),
    ("{} sessions", "{} 个会话"),
    ("{} used", "已用 {}"),
    ("{} {}", "{} {}"),
    ("{} {} · {}", "{} {} · {}"),
    ("{} {} · {} session{}", "{} {} · {} 个会话{}"),
    ("{} {} · {} · No tracked turns", "{} {} · {} · 无跟踪回合"),
    ("{} · Development preview", "{} · 开发预览"),
    ("{} · {}\nHold {} to transcribe, release to finish. {}. Ctrl+Shift+V toggles recording in the composer. Audio streams to Nari. After transcription, Jev chooses a coding agent or a quick navigation action.", "{} · {}\n按住 {} 进行转写，松开即完成。{}。在输入框中按 Ctrl+Shift+V 切换录音。音频会传输到 Nari。转写完成后，Jev 会选择编码代理或执行快捷导航操作。"),
    ("{} · {} · {} est.", "{} · {} · 约 {}"),
    ("{}: {} {}", "{}：{} {}"),
    ("{}d ago", "{} 天前"),
    ("{}h ago", "{} 小时前"),
    ("{}m ago", "{} 分钟前"),
    ("{}s elapsed · waiting for readiness checks", "已用 {} 秒 · 正在等待就绪检查"),
    ("{}s elapsed · {}s on this step", "已用 {} 秒 · 当前步骤 {} 秒"),
    ("‹ Back to chat", "‹ 返回聊天"),
    ("←  Focus left", "←  向左聚焦"),
    ("←  Move left", "←  向左移动"),
    ("↑  Move up", "↑  向上移动"),
    ("↑  Strip above", "↑  上一条带"),
    ("↑ {} in", "↑ {} 输入"),
    ("→  Focus right", "→  向右聚焦"),
    ("→  Move right", "→  向右移动"),
    ("↓  Move down", "↓  向下移动"),
    ("↓  Strip below", "↓  下一条带"),
    ("↓ {} out", "↓ {} 输出"),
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
