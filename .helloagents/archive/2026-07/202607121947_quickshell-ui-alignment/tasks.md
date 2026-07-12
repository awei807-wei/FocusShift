# FocusShift Quickshell UI 风格对齐 — 任务分解

## 拆分原则
- 默认按端到端垂直切片拆分，每项都包含实现与可验证结果。
- `AFK` 表示代理可独立完成；`HITL` 表示需要外部输入或人工决策。

## 任务列表
- [√] 任务1（AFK）：冻结 Quickshell 设计映射（涉及文件：`~/.config/quickshell/shell.qml`、`.helloagents/DESIGN.md`；完成标准：颜色、字体、圆角、间距和状态规则有明确契约；验证方式：源码对照审计）
- [√] 任务2（AFK）：实现 GTK4 Zen/telemetry UI（涉及文件：`src/style.css`、`src/styles/content.css`、`src/ui/view.rs`、`src/window_row.rs`、`src/ui.rs`；完成标准：主界面与状态样式完成且功能不退化；验证方式：Rust 质量门禁与 niri 实机冒烟）
- [√] 任务3（AFK）：完成文档、视觉证据和归档（涉及文件：`README.md`、`.helloagents/`；完成标准：760×680 成功态、搜索态和状态矩阵验收通过；验证方式：实际截图审查与一致性审计）

## 进度
- 当前：全部任务完成，等待归档。
- 已完成：3/3。
