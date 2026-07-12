use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
pub struct FocusTimestamp {
    pub secs: u64,
    pub nanos: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct WindowInfo {
    pub id: u64,
    pub title: Option<String>,
    pub app_id: Option<String>,
    pub pid: Option<i32>,
    pub workspace_id: Option<u64>,
    pub is_focused: bool,
    pub focus_timestamp: Option<FocusTimestamp>,
}

impl WindowInfo {
    /// Returns whether this window matches a user-entered search query.
    pub fn matches_query(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        let text_match = [&self.title, &self.app_id]
            .into_iter()
            .flatten()
            .any(|value| value.to_lowercase().contains(&query));
        let numeric_match = [
            Some(self.id.to_string()),
            self.pid.map(|value| value.to_string()),
            self.workspace_id.map(|value| value.to_string()),
        ]
        .into_iter()
        .flatten()
        .any(|value| value.contains(&query));

        text_match || numeric_match
    }
}

/// Parses niri's stable JSON output, removes the panel/current window and ranks by recency.
pub fn parse_and_rank_windows(
    json: &str,
    own_pid: u32,
) -> Result<Vec<WindowInfo>, serde_json::Error> {
    let mut windows: Vec<WindowInfo> = serde_json::from_str(json)?;

    windows.retain(|window| {
        let belongs_to_panel = window.pid.and_then(|pid| u32::try_from(pid).ok()) == Some(own_pid);
        !window.is_focused && !belongs_to_panel
    });
    windows.sort_by(|left, right| {
        right
            .focus_timestamp
            .cmp(&left.focus_timestamp)
            .then_with(|| left.id.cmp(&right.id))
    });

    Ok(windows)
}

/// Formats niri's monotonic focus timestamp as a concise relative label.
pub fn format_relative_focus_time(timestamp: Option<&FocusTimestamp>, now_micros: u64) -> String {
    let Some(timestamp) = timestamp else {
        return "从未聚焦".to_owned();
    };
    let timestamp_micros = timestamp
        .secs
        .saturating_mul(1_000_000)
        .saturating_add(u64::from(timestamp.nanos) / 1_000);
    let elapsed_secs = now_micros.saturating_sub(timestamp_micros) / 1_000_000;

    match elapsed_secs {
        0..=4 => "刚刚".to_owned(),
        5..=59 => format!("{elapsed_secs} 秒前"),
        60..=3_599 => format!("{} 分钟前", elapsed_secs / 60),
        3_600..=86_399 => format!("{} 小时前", elapsed_secs / 3_600),
        _ => format!("{} 天前", elapsed_secs / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window_fixture() -> WindowInfo {
        WindowInfo {
            id: 42,
            title: Some("Codex · FocusShift".to_owned()),
            app_id: Some("Kitty".to_owned()),
            pid: Some(3141),
            workspace_id: Some(7),
            is_focused: false,
            focus_timestamp: Some(FocusTimestamp {
                secs: 100,
                nanos: 20,
            }),
        }
    }

    #[test]
    fn should_match_title_and_app_id_case_insensitively() {
        let window = window_fixture();

        assert!(window.matches_query("codex"));
        assert!(window.matches_query("KITTY"));
        assert!(!window.matches_query("wechat"));
    }

    #[test]
    fn should_match_window_process_and_workspace_identifiers() {
        let window = window_fixture();

        assert!(window.matches_query("42"));
        assert!(window.matches_query("3141"));
        assert!(window.matches_query("7"));
    }

    #[test]
    fn should_format_focus_time_in_the_largest_useful_relative_unit() {
        let now_micros = 300_000_000_000;
        let cases = [
            (299_998, "刚刚"),
            (299_955, "45 秒前"),
            (299_700, "5 分钟前"),
            (292_800, "2 小时前"),
            (40_800, "3 天前"),
        ];

        for (secs, expected) in cases {
            let timestamp = FocusTimestamp { secs, nanos: 0 };
            assert_eq!(
                format_relative_focus_time(Some(&timestamp), now_micros),
                expected
            );
        }
        assert_eq!(format_relative_focus_time(None, now_micros), "从未聚焦");
    }

    #[test]
    fn should_match_a_blank_query_when_optional_metadata_is_missing() {
        let window = WindowInfo {
            id: u64::MAX,
            title: None,
            app_id: None,
            pid: None,
            workspace_id: None,
            is_focused: false,
            focus_timestamp: None,
        };

        assert!(window.matches_query("  "));
    }

    #[test]
    fn should_report_invalid_json_instead_of_returning_partial_data() {
        let result = parse_and_rank_windows("[{\"id\": 1}]", 999);

        assert!(result.is_err());
    }

    #[test]
    fn should_clamp_a_future_monotonic_timestamp_to_just_now() {
        let timestamp = FocusTimestamp {
            secs: 301_000,
            nanos: 0,
        };

        assert_eq!(
            format_relative_focus_time(Some(&timestamp), 300_000_000_000),
            "刚刚"
        );
    }

    #[test]
    fn should_exclude_current_and_panel_windows_then_rank_missing_timestamps_last() {
        let json = r#"
        [
          {"id": 10, "title": "Older", "app_id": "kitty", "pid": 100,
           "workspace_id": 1, "is_focused": false,
           "focus_timestamp": {"secs": 20, "nanos": 0}, "future_field": true},
          {"id": 11, "title": "Current", "app_id": "browser", "pid": 101,
           "workspace_id": 2, "is_focused": true,
           "focus_timestamp": {"secs": 40, "nanos": 0}},
          {"id": 12, "title": "Panel", "app_id": "dev.focusshift.Demo", "pid": 999,
           "workspace_id": 2, "is_focused": false,
           "focus_timestamp": {"secs": 50, "nanos": 0}},
          {"id": 13, "title": "Never focused", "app_id": "files", "pid": null,
           "workspace_id": null, "is_focused": false, "focus_timestamp": null},
          {"id": 14, "title": "Newest", "app_id": "QQ", "pid": 102,
           "workspace_id": 3, "is_focused": false,
           "focus_timestamp": {"secs": 30, "nanos": 7}}
        ]
        "#;

        let windows = parse_and_rank_windows(json, 999).expect("fixture must be valid JSON");

        assert_eq!(
            windows.iter().map(|window| window.id).collect::<Vec<_>>(),
            vec![14, 10, 13]
        );
    }
}
