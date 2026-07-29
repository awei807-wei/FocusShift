# FocusShift

FocusShift 是一个面向 niri 的 Rust/GTK4 窗口切换面板 Demo。它隐藏当前窗口，按最近聚焦时间排列其他窗口，并允许通过搜索、键盘或鼠标把焦点转移到目标窗口。

## 功能

- 从 `niri msg --json windows` 读取窗口。
- 排除 `is_focused=true` 的窗口和 FocusShift 自身 PID。
- 按 `focus_timestamp` 从最近到最早排序。
- 根据 App ID 与桌面入口的 `StartupWMClass` 解析系统软件图标，无法匹配时使用通用应用图标。
- 展示相对聚焦时间、工作区 ID、窗口 ID、标题、App ID 和 PID。
- 搜索标题、App ID、PID、窗口 ID 和工作区 ID。
- 聚焦失败时保留面板并显示可操作的错误信息。

## 环境

- niri，并支持 `niri msg action focus-window --id`。
- Rust 1.92 或更新版本。
- GTK 4.22 开发库和 `pkg-config`。

本 Demo 已在 niri 26.04、Rust 1.93.1、GTK 4.22.4 上完成实机验证。

## 界面风格

界面参考本机 `~/.config/quickshell/` 的 Zen/telemetry 设计语言，复用其近黑灰阶、`#5a9a8a` 强调色、2px 小圆角、1px 描边和终端式信息层级。FocusShift 不在运行时读取或修改 Quickshell 配置；字体优先使用 `JetBrainsMono Nerd Font`，未安装时回退到系统等宽字体。

Arch Linux 示例：

```bash
sudo pacman -S rust gtk4 pkgconf
```

## 运行

在 niri 会话内执行：

```bash
cargo run
```

## 操作

| 操作 | 行为 |
|---|---|
| 输入文字 | 即时筛选窗口 |
| `Enter` | 聚焦第一个匹配结果并关闭面板 |
| `↓` | 从搜索框进入结果列表 |
| `↑` / `↓` | 在结果之间移动 |
| 鼠标单击 | 聚焦该窗口并关闭面板 |
| `Ctrl+R` | 重新读取 niri 窗口 |
| `Escape` | 关闭面板 |

## 验证

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo build
```

## Demo 边界

FocusShift 只处理 niri 暴露的顶层窗口。终端内部的 Codex、SSH、标签页或分屏不会自动成为独立结果；若终端标题包含对应名称，仍可通过标题搜索。窗口 ID 仅在窗口存活期间有效，不会持久化。最终界面颜色由 GTK 样式控制，但 niri 用户配置中的窗口透明度规则仍可能改变合成后的整体透明度。
