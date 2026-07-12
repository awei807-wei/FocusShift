use gtk::gdk;
use gtk::prelude::*;
use gtk::{
    Align, ApplicationWindow, Box as GtkBox, Button, Image, Label, ListBox, Orientation,
    ScrolledWindow, SearchEntry, Spinner, Stack,
};

use super::{STATE_EMPTY, STATE_ERROR, STATE_LIST, STATE_LOADING, Ui};

pub(super) fn build_content(window: ApplicationWindow) -> (GtkBox, Ui) {
    let root = GtkBox::new(Orientation::Vertical, 0);
    root.add_css_class("panel-root");
    root.set_accessible_role(gtk::AccessibleRole::Main);

    let shell = GtkBox::new(Orientation::Vertical, 14);
    shell.add_css_class("panel-shell");

    let header = GtkBox::new(Orientation::Horizontal, 12);
    let heading = GtkBox::new(Orientation::Vertical, 3);
    heading.set_hexpand(true);
    let eyebrow = Label::new(Some("[ WINDOW_SELECT ]"));
    eyebrow.add_css_class("eyebrow");
    eyebrow.set_xalign(0.0);
    let title = Label::new(Some("最近窗口"));
    title.add_css_class("panel-title");
    title.set_xalign(0.0);
    heading.append(&eyebrow);
    heading.append(&title);

    let close = icon_button("window-close-symbolic", "关闭");
    let close_window = window.clone();
    close.connect_clicked(move |_| close_window.close());
    header.append(&heading);
    header.append(&close);

    let controls = GtkBox::new(Orientation::Horizontal, 10);
    controls.add_css_class("controls");
    let search = SearchEntry::builder()
        .placeholder_text("FILTER :: 标题 / APP_ID / PID / WIN_ID / WS_ID")
        .hexpand(true)
        .build();
    search.add_css_class("search-entry");
    search.set_key_capture_widget(Some(&window));
    search.set_accessible_role(gtk::AccessibleRole::SearchBox);
    search.update_property(&[
        gtk::accessible::Property::Label("搜索窗口"),
        gtk::accessible::Property::Description("按标题、App ID、PID、窗口 ID 或工作区 ID 筛选"),
    ]);
    let refresh = icon_button("view-refresh-symbolic", "刷新窗口列表");
    controls.append(&search);
    controls.append(&refresh);

    let count = Label::new(Some("SYNCING NIRI WINDOWS"));
    count.add_css_class("count-label");
    count.set_xalign(0.0);
    count.set_accessible_role(gtk::AccessibleRole::Status);

    let stack = Stack::new();
    stack.add_css_class("content-stack");
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);
    stack.set_transition_duration(180);

    let loading = loading_view();
    let (empty, empty_title, empty_detail) = message_view(
        "edit-find-symbolic",
        "NO OTHER WINDOWS",
        "打开另一个窗口后刷新即可看到结果。",
        None,
    );
    let retry = Button::with_label("RETRY NIRI SYNC");
    retry.add_css_class("retry-button");
    retry.update_property(&[gtk::accessible::Property::Label("重新读取 niri 窗口")]);
    let (error, error_title, error_detail) = message_view(
        "dialog-warning-symbolic",
        "NIRI SYNC ERROR",
        "请确认应用运行在 niri 会话中。",
        Some(&retry),
    );
    error.add_css_class("error-view");
    error.set_accessible_role(gtk::AccessibleRole::Alert);

    let list = ListBox::new();
    list.add_css_class("window-list");
    list.set_activate_on_single_click(true);
    list.set_selection_mode(gtk::SelectionMode::Single);
    list.update_property(&[gtk::accessible::Property::Label("可切换窗口")]);
    let scroller = ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .child(&list)
        .build();
    scroller.add_css_class("results-scroller");

    stack.add_named(&loading, Some(STATE_LOADING));
    stack.add_named(&scroller, Some(STATE_LIST));
    stack.add_named(&empty, Some(STATE_EMPTY));
    stack.add_named(&error, Some(STATE_ERROR));
    stack.set_visible_child_name(STATE_LOADING);

    let footer = Label::new(Some("↑↓ MOVE   ENTER FOCUS   ESC CLOSE   CTRL+R SYNC"));
    footer.add_css_class("footer-hint");
    footer.set_xalign(0.5);

    shell.append(&header);
    shell.append(&controls);
    shell.append(&count);
    shell.append(&stack);
    shell.append(&footer);
    root.append(&shell);

    let ui = Ui {
        window,
        search,
        refresh,
        retry,
        count,
        stack,
        list,
        empty_title,
        empty_detail,
        error_title,
        error_detail,
    };
    (root, ui)
}

fn loading_view() -> GtkBox {
    let view = GtkBox::new(Orientation::Vertical, 10);
    view.add_css_class("message-view");
    view.set_halign(Align::Center);
    view.set_valign(Align::Center);
    view.set_accessible_role(gtk::AccessibleRole::Status);
    let spinner = Spinner::new();
    spinner.add_css_class("loading-spinner");
    spinner.start();
    let label = Label::new(Some("SYNCING NIRI WINDOWS"));
    label.add_css_class("message-title");
    view.append(&spinner);
    view.append(&label);
    view
}

fn message_view(
    icon_name: &str,
    title: &str,
    detail: &str,
    action: Option<&Button>,
) -> (GtkBox, Label, Label) {
    let view = GtkBox::new(Orientation::Vertical, 8);
    view.add_css_class("message-view");
    view.set_halign(Align::Center);
    view.set_valign(Align::Center);
    let icon = Image::from_icon_name(icon_name);
    icon.add_css_class("message-icon");
    let title_label = Label::new(Some(title));
    title_label.add_css_class("message-title");
    let detail_label = Label::new(Some(detail));
    detail_label.add_css_class("message-detail");
    detail_label.set_wrap(true);
    detail_label.set_max_width_chars(52);
    view.append(&icon);
    view.append(&title_label);
    view.append(&detail_label);
    if let Some(action) = action {
        view.append(action);
    }
    (view, title_label, detail_label)
}

fn icon_button(icon_name: &str, tooltip: &str) -> Button {
    let button = Button::from_icon_name(icon_name);
    button.add_css_class("icon-button");
    button.set_tooltip_text(Some(tooltip));
    button.update_property(&[gtk::accessible::Property::Label(tooltip)]);
    button
}

pub(super) fn install_styles() {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(concat!(
        include_str!("../style.css"),
        "\n",
        include_str!("../styles/content.css")
    ));
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
