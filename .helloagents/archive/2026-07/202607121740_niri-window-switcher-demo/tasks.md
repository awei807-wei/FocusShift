# FocusShift niri 窗口切换面板 Demo — 任务分解

## 拆分原则
- 默认按端到端垂直切片拆分：每个任务交付一个可验证行为，而不是单独交付某一层。
- `AFK` 表示代理可独立完成；`HITL` 表示需要用户决策、外部凭据、人工视觉确认或手动验收。
- 厚任务必须继续拆小；横向前置任务只在确有技术依赖时保留。

## 任务列表
- [√] 任务1（AFK）：建立 Rust 项目并交付可测试的 niri 窗口数据链路（依赖：无；涉及文件：`Cargo.toml`、`src/model.rs`、`src/niri.rs`；预期变更：解析、过滤、排序、搜索、相对时间和聚焦命令；完成标准：模型单测通过且实机能读取窗口；验证方式：`cargo test`、`niri msg --json windows`）
- [√] 任务2（AFK）：交付完整 GTK4 搜索与切换面板（依赖：任务1；涉及文件：`src/main.rs`、`src/ui.rs`、`src/ui/view.rs`、`src/window_row.rs`、`src/style.css`；预期变更：成功/加载/空/错误状态、字段展示、键盘与鼠标交互；完成标准：界面启动且能聚焦目标窗口；验证方式：`cargo run` 实机冒烟）
- [√] 任务3（AFK）：完成质量、视觉与交付闭环（依赖：任务2；涉及文件：`README.md`、`.helloagents/`；预期变更：运行说明、测试与视觉证据、状态更新和方案归档；完成标准：格式化、测试、Clippy、构建、截图验收全部通过；验证方式：执行项目验证命令并检查截图）

## Codex /goal 执行入口
/goal 按 `.helloagents/plans/202607121740_niri-window-switcher-demo/tasks.md` 执行本方案；遵守 `requirements.md`、`plan.md`、`contract.json`。默认主执行命令是 `~auto`；按顺序完成所有 AFK 任务；HITL 仅在缺少外部决策、凭据或人工验收时暂停。不要把完整需求文档直接当作 `/goal` 目标。全部 AFK 任务完成后必须进入 `~qa`，写最新质量证据并完成 HelloAGENTS 收尾，再标记 goal complete。

## 进度
- 已完成：3/3 个 AFK 任务全部通过验证，方案进入归档。
