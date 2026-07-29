use focus_shift::model::{WindowInfo, format_relative_focus_time};
use gtk::pango::{EllipsizeMode, WrapMode};
use gtk::prelude::*;
use gtk::{Align, Box as GtkBox, Label, ListBoxRow, Orientation};

use crate::app_icon;

pub fn build(window: &WindowInfo, rank: usize, now_micros: u64) -> ListBoxRow {
    let row = ListBoxRow::new();
    row.set_widget_name(&format!("window-{}", window.id));
    row.add_css_class("window-row");
    row.add_css_class(match rank {
        0 => "recent-first",
        1..=2 => "recent-near",
        _ => "recent-rest",
    });
    row.set_activatable(true);
    row.set_selectable(true);

    let content = GtkBox::new(Orientation::Horizontal, 12);
    content.add_css_class("window-row-content");

    let identity = GtkBox::new(Orientation::Horizontal, 0);
    identity.add_css_class("window-identity");

    let icon_slot = GtkBox::new(Orientation::Vertical, 0);
    icon_slot.add_css_class("app-icon-slot");
    icon_slot.set_valign(Align::Fill);
    icon_slot.set_halign(Align::Center);
    icon_slot.append(&app_icon::build(window.app_id.as_deref()));
    identity.append(&icon_slot);

    let rank_slot = GtkBox::new(Orientation::Vertical, 0);
    rank_slot.add_css_class("rank-slot");
    rank_slot.set_valign(Align::Fill);
    rank_slot.set_halign(Align::Center);
    let rank_label = Label::new(Some(&format!("{:02}", rank + 1)));
    rank_label.add_css_class("rank-label");
    rank_label.set_valign(Align::Center);
    rank_slot.append(&rank_label);
    identity.append(&rank_slot);
    content.append(&identity);

    let text_column = GtkBox::new(Orientation::Vertical, 5);
    text_column.set_hexpand(true);

    let primary = GtkBox::new(Orientation::Horizontal, 12);
    let title_label = Label::new(Some(title(window)));
    title_label.add_css_class("window-title");
    title_label.set_ellipsize(EllipsizeMode::End);
    title_label.set_hexpand(true);
    title_label.set_xalign(0.0);

    let relative_time = format_relative_focus_time(window.focus_timestamp.as_ref(), now_micros);
    let time = Label::new(Some(&relative_time));
    time.add_css_class("time-label");
    time.set_valign(Align::Center);
    primary.append(&title_label);
    primary.append(&time);

    let metadata = Label::new(Some(&metadata(window)));
    metadata.add_css_class("meta-label");
    metadata.set_wrap(true);
    metadata.set_wrap_mode(WrapMode::WordChar);
    metadata.set_lines(2);
    metadata.set_xalign(0.0);
    let description = full_description(window, &relative_time);
    metadata.set_tooltip_text(Some(&description));

    text_column.append(&primary);
    text_column.append(&metadata);
    content.append(&text_column);
    row.set_child(Some(&content));
    row.set_tooltip_text(Some(&description));
    row.set_accessible_role(gtk::AccessibleRole::ListItem);
    row.update_property(&[
        gtk::accessible::Property::Label(title(window)),
        gtk::accessible::Property::Description(&description),
    ]);
    row
}

pub fn id(row: &ListBoxRow) -> Option<u64> {
    row.widget_name()
        .strip_prefix("window-")
        .and_then(|value| value.parse().ok())
}

fn title(window: &WindowInfo) -> &str {
    window
        .title
        .as_deref()
        .filter(|title| !title.trim().is_empty())
        .unwrap_or("无标题窗口")
}

fn metadata(window: &WindowInfo) -> String {
    let workspace = optional_number(window.workspace_id);
    let app_id = window.app_id.as_deref().unwrap_or("未知应用");
    let pid = window
        .pid
        .map_or_else(|| "—".to_owned(), |pid| pid.to_string());
    format!(
        "WS {workspace}  ·  WIN {}  ·  APP {app_id}  ·  PID {pid}",
        window.id
    )
}

fn full_description(window: &WindowInfo, relative_time: &str) -> String {
    format!(
        "{}；{}；最近聚焦 {relative_time}",
        title(window),
        metadata(window)
    )
}

fn optional_number(value: Option<u64>) -> String {
    value.map_or_else(|| "—".to_owned(), |value| value.to_string())
}
