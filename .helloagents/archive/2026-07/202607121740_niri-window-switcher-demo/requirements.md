# FocusShift niri 窗口切换面板 Demo — 需求

确认后冻结，执行阶段不可修改。如需变更必须回到设计阶段重新确认。

## 核心目标
为 niri 用户提供一个 Rust 编写的可视化窗口切换面板，快速查看最近使用的窗口并把焦点转移到选中的窗口。

## 功能边界
- 从 `niri msg --json windows` 获取窗口数据。
- 排除当前处于焦点的窗口，并额外排除面板自身 PID，避免启动时序竞争。
- 按 `focus_timestamp` 从最近到最早排序，无时间戳的窗口置底。
- 每项显示相对聚焦时间、工作区 ID、窗口 ID、标题、App ID、PID。
- 支持按标题、App ID、PID、窗口 ID、工作区 ID 即时搜索。
- 支持鼠标点击或 Enter 聚焦首个匹配窗口，Escape 关闭，手动刷新列表。
- 覆盖加载、成功、空结果和 niri IPC 错误状态。

## 非目标
- 不支持 niri 以外的合成器。
- 不解析终端内部前台进程、标签页或分屏。
- 不实现常驻后台、全局快捷键注册、事件流订阅、安装包或自启动。
- 不把 niri 窗口 ID 持久化。

## 技术约束
- 开发验证环境使用 Rust 1.93.1；项目最低 Rust 版本为 1.92，并使用 GTK4 0.11.4、Serde。
- 使用 `std::process::Command` 参数数组调用 niri，禁止拼接 shell 命令。
- JSON 解析必须允许 niri 后续增加未知字段。
- UI 样式遵循 `.helloagents/DESIGN.md`。

## 质量要求
- 窗口过滤、排序、搜索和 JSON 解析具备单元测试。
- `cargo fmt --check`、`cargo test`、`cargo clippy -- -D warnings`、`cargo build` 全部通过。
- 关键控件键盘可达，错误信息具体可操作。
- 在实际 niri 环境完成主界面截图和焦点动作的非破坏性验证。
