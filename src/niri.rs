use std::fmt;
use std::io;
use std::process::Command;

use crate::model::{WindowInfo, parse_and_rank_windows};

#[derive(Debug)]
pub struct NiriError {
    context: &'static str,
    detail: String,
}

impl NiriError {
    fn from_io(context: &'static str, error: io::Error) -> Self {
        let detail = if error.kind() == io::ErrorKind::NotFound {
            "未找到 niri 命令，请确认 niri 已安装且 PATH 配置正确".to_owned()
        } else {
            error.to_string()
        };
        Self { context, detail }
    }

    fn rejected(context: &'static str, detail: String) -> Self {
        Self { context, detail }
    }
}

impl fmt::Display for NiriError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}：{}", self.context, self.detail)
    }
}

impl std::error::Error for NiriError {}

/// Loads open niri windows, excluding the focused window and this process.
pub fn load_windows() -> Result<Vec<WindowInfo>, NiriError> {
    let output = run_niri("无法读取 niri 窗口", &["msg", "--json", "windows"])?;
    parse_and_rank_windows(&output, std::process::id()).map_err(|error| {
        NiriError::rejected(
            "无法解析 niri 窗口数据",
            format!("JSON 格式不兼容：{error}"),
        )
    })
}

/// Asks niri to move focus to the currently open window with this id.
pub fn focus_window(id: u64) -> Result<(), NiriError> {
    let id = id.to_string();
    run_niri(
        "无法聚焦目标窗口",
        &["msg", "action", "focus-window", "--id", &id],
    )?;
    Ok(())
}

fn run_niri(context: &'static str, args: &[&str]) -> Result<String, NiriError> {
    let output = Command::new("niri")
        .args(args)
        .output()
        .map_err(|error| NiriError::from_io(context, error))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        let detail = if stderr.is_empty() {
            format!("niri 返回退出状态 {}", output.status)
        } else {
            stderr
        };
        return Err(NiriError::rejected(context, detail));
    }

    String::from_utf8(output.stdout)
        .map_err(|error| NiriError::rejected(context, format!("niri 返回了非 UTF-8 数据：{error}")))
}
