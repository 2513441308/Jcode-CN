# 简体中文界面与语言设置设计（方案 A）

日期：2026-12-26

## 目标

给 Jcode Desktop 增加运行时可切换的界面语言，至少包含 English（默认）和简体中文，语言选项放在设置面板里，选择持久化到 `config.toml`，切换后无需重启立即生效。

## 非目标

- 不翻译模型回复、会话标题、文件路径、代码、终端内容、日志和开发者诊断信息。
- 不引入第三方 i18n 依赖，不依赖外部语言包文件。
- 不做除 English / 简体中文以外的语言（结构上可扩展）。
- 不改变英文模式下的任何现有行为或文案。

## 做法（已选方案 A）

### 1. 语言状态与持久化（`jcode-desktop-ui-core`）

- 在 `config.rs` 增加：
  - `Language` 枚举（`English`、`SimplifiedChinese`），serde 序列化为 `english` / `zh_cn`，提供 `id()`、`label()`、`ALL`、`from_id()`。
  - `AppearanceConfig` 增加 `language: Language`，默认 `English`；`normalize()` 对未知值回退英文。
  - `persist_language(language)`，测试构建下为 no-op，和 `persist_theme` 同模式，写入 `[desktop.appearance] language = "zh_cn"`，保留注释与其他配置。
- 新增 `i18n.rs` 模块：
  - 全局 `ACTIVE_LANGUAGE: AtomicU8`，首次读取时从 `config::get().appearance.language` 初始化（和 `Theme` 的初始化方式一致）。
  - `active_language() -> Language`、`set_language(Language)`。
  - `tr(en: &'static str) -> &'static str`：英文直接返回原字符串；中文在静态翻译表里查找，查不到回退英文。
  - `tr_format(en: &'static str, args: ...)` 或直接约定对带插值的文案用 `format!("{}", ...)` 包一层 `tr` 的模板（模板中的 `{name}` 占位符保留，参数用命名参数传入），保证英文原文仍是 key。

### 2. 翻译表

- `i18n.rs` 内用 `match` 或 `phf`-style 静态数组（不新增依赖，用 `match` 即可）维护英文 → 简体中文映射，按界面区域分组并加注释。
- 带变量的文案：英文 key 保留完整模板（如 `"Panel width 25%"` 无变量；`"{} sessions"` 这类用 `tr_fmt("{} sessions", &[arg])` 或 `tr_format` 辅助函数，中文模板 `"{} 个会话"`），保证英文模式下输出与原实现逐字符一致。
- 动态拼接的句子尽量先改成完整模板再翻译；确实无法枚举的保留英文。

### 3. 设置里的语言选项（`jcode-desktop-ui`）

- 在 `workspace.rs` 的 `render_settings` 中增加一个“Language / 语言”区块，行样式与现有设置行一致（`rounded_sm`、`PANEL_BG`、hover `TOOL_BG`、`debug_selector`），显示当前语言并列出可选语言：
  - 简体中文模式下显示 `语言`、`English`、`简体中文`；
  - 点击后调用 `set_language`、`config::persist_language`，并 `cx.refresh_windows()` 让所有窗口立即重绘；
  - 单面板模式（`single_panel`）也显示语言选项（设置面板里本就可见）。
- `Settings` 面板本身的所有可见文案都走 `tr`。

### 4. 界面接入点

- `jcode-desktop-ui` 中所有面向用户的静态文案（`child("...")`、`label("...")`、`tooltip("...")`、`title("...")`、占位符、按钮、空状态、提示语、设置行、主题名、侧边栏标签、输入框提示、模型选择器、登录/账号界面、更新提示、快捷键提示等）改为 `tr("...")`。
- `jcode-desktop-ui-core` 的 `theme.rs` 主题显示名通过 `tr` 翻译（`ThemePreset::label()` 返回英文 key，渲染处调用 `tr`）。
- `jcode-desktop-ui` 依赖 `ui-core`，`accounts-ui` / `voice` 也依赖 `ui-core`，它们内部的可见文案同样可以调用 `tr`；若 `ui-core` 的 `i18n` 为 `pub`，无需新增依赖。
- 优先覆盖：侧边栏、设置、主题、工作区、输入框、面板控制、模型选择、登录/账号、常见弹窗和提示；随后补齐其余面板和提示文案。所有改动以“英文模式输出不变”为准，测试中的断言不受影响。

### 5. 测试

- `ui-core`：语言枚举序列化/反序列化、`normalize` 回退、`persist_language` 保留注释、`tr` 英文直通与中文命中/回退、`set_language` 切换。
- `ui`：设置面板显示语言选项、点击后切换语言并持久化（测试构建下不写盘）、切换后设置页文案为中文。
- 现有测试保持通过；`cargo test` 无法在本机完整跑 UI 测试时，至少跑 `ui-core` 和受影响的非 UI 测试，并尽量 `cargo check` 全工作区。

## 范围

本轮按“先主界面、再补边缘”推进：先完成上述接入点和设置项，保证可切换、可持久化、主界面完整汉化；剩余长尾文案（低频面板、错误提示）在同一个翻译表里逐步补齐，不改变架构。
