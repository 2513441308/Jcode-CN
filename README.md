# Jcode Desktop

[Jcode](https://github.com/1jehuang/jcode) 的原生桌面客户端，在一个工作区中整合 AI 编码会话、终端与远程机器。

本仓库是 [1jehuang/jcode-desktop](https://github.com/1jehuang/jcode-desktop) 的简体中文定制版，在保留上游内核与同步能力的基础上增加了简体中文界面和全新的黄蓝渐变红色 J 应用图标。

- [下载](https://jcode.sh/desktop)
- [对比 Desktop 各版本](https://jcode.sh/releases#visual-desktop)（使用与已发布 Linux 构建相同的示例）
- [用户与开发者指南](docs/desktop-guide.md)
- [产品愿景](PRODUCT.md)

## 简体中文界面

在「设置」中新增了「语言」选项，可在 English 与简体中文之间实时切换，无需重启。语言选择会保存在 `config.toml` 的 `[desktop.appearance] language` 中（`"english"` / `"zh_cn"`）。

- 界面文案采用运行时翻译表：源码保留英文原文作为键，选择中文后按表替换，未收录的文案回退为英文。
- 切换语言后会立即刷新所有已打开的窗口，包括示例提示词。
- 如需同步上游：本仓库保留了完整 Git 历史，`upstream` 指向 `1jehuang/jcode-desktop`，可以执行 `git fetch upstream && git merge upstream/main`。

## 单面板窗口

运行 `jcode-desktop --single-panel` 可在独立的原生窗口中打开单个聊天面板，不显示工作区侧边栏、标签页和导航。即使已打开其他 Jcode 窗口，每次启动也会打开一个全新的独立窗口。

运行 `jcode-desktop --resume` 可让该窗口直接从会话浏览器启动，支持搜索历史记录和对话预览。控制方式与详情见[单面板模式](docs/single-panel.md)。

## 语音输入

将鼠标悬停在输入框旁的麦克风图标上可查看平台快捷键。按住语音键可实时转写，松开后由 Jev 路由该语音内容。如果在麦克风仍在连接时松开，则会取消本次尝试。

- **Copilot 键盘：** 在获得焦点的 Jcode 窗口（包括独立聊天窗口）中按住物理 Copilot 键。在 Linux 上，请勿在合成器中绑定该键，以确保按下和松开事件都能到达窗口。失去焦点会安全结束本地采集。仅支持单次触发的全局切换绑定无法实现按住说话，且可能作用于错误的窗口。
- **macOS：** 按住 **Command+Shift+M**。原生全局快捷键在可用时会转发按下和松开两个事件；若该组合已被其他应用占用，仍会使用聚焦窗口内的处理器。
- **点击或输入框备用方式：** 点击麦克风或按 **Ctrl+Shift+V** 可开始/停止录音，无需按住按键。

音频会传输到 Nari。本地转写完成后，Jev 会发送或排队代理任务、执行受支持的导航操作，或将不确定的输入保留在草稿中。常驻的决策卡片会显示问题、Yes 概率和结果。已有的输入文本和附件会被保留。服务商配置与限制见[语音路由](docs/voice-session-navigation.md)。对于能够向现有主宿主传递按下和松开事件的集成，可使用显式的 `--voice-press` 和 `--voice-release` 命令。

## 开发

需要 Rust 以及同级的 [Jcode 检出](https://github.com/1jehuang/jcode)：

```sh
cargo run -p jcode-desktop
```

按 **Ctrl+R** 可重新构建并热重载 UI 更改。

在此检出中打开的代理会话会自动使用 [Desktop 自开发模式](docs/desktop-selfdev.md)，带有 Desktop 专用的系统提示词和 `desktop_selfdev` 工具，与 CLI/TUI 的自开发模式相互独立。
