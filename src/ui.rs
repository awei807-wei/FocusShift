use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{self, TryRecvError};
use std::thread;
use std::time::Duration;

use focus_shift::model::WindowInfo;
use focus_shift::niri;
use gtk::gdk;
use gtk::glib::{self, ControlFlow, Propagation};
use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Button, EventControllerKey, Label, ListBox, SearchEntry, Stack,
};

use crate::window_row;

mod view;

const STATE_LOADING: &str = "loading";
const STATE_LIST: &str = "list";
const STATE_EMPTY: &str = "empty";
const STATE_ERROR: &str = "error";

type WindowStore = Rc<RefCell<Vec<WindowInfo>>>;

#[derive(Clone)]
struct Ui {
    window: ApplicationWindow,
    search: SearchEntry,
    refresh: Button,
    retry: Button,
    count: Label,
    stack: Stack,
    list: ListBox,
    empty_title: Label,
    empty_detail: Label,
    error_title: Label,
    error_detail: Label,
}

pub fn build(application: &Application) {
    view::install_styles();

    let window = ApplicationWindow::builder()
        .application(application)
        .title("FocusShift")
        .default_width(760)
        .default_height(680)
        .decorated(false)
        .resizable(true)
        .build();
    window.add_css_class("focus-shift");
    window.set_size_request(560, 420);

    let (root, ui) = view::build_content(window.clone());
    window.set_child(Some(&root));

    let store = Rc::new(RefCell::new(Vec::new()));
    connect_interactions(&ui, &store);

    window.present();
    ui.search.grab_focus();
    let initial_ui = ui.clone();
    let initial_store = store.clone();
    glib::timeout_add_local_once(Duration::from_millis(140), move || {
        refresh_windows(&initial_ui, &initial_store);
    });
}

fn connect_interactions(ui: &Ui, store: &WindowStore) {
    let search_ui = ui.clone();
    let search_store = store.clone();
    ui.search.connect_search_changed(move |_| {
        if search_ui.refresh.is_sensitive() {
            render_windows(&search_ui, &search_store.borrow());
        }
    });

    let activate_ui = ui.clone();
    ui.list.connect_row_activated(move |_, row| {
        if let Some(id) = window_row::id(row) {
            activate_window(&activate_ui, id);
        }
    });

    let enter_ui = ui.clone();
    ui.search
        .connect_activate(move |_| activate_first_result(&enter_ui));

    for button in [&ui.refresh, &ui.retry] {
        let refresh_ui = ui.clone();
        let refresh_store = store.clone();
        button.connect_clicked(move |_| refresh_windows(&refresh_ui, &refresh_store));
    }

    let keys = EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let key_ui = ui.clone();
    let key_store = store.clone();
    keys.connect_key_pressed(move |_, key, _, modifiers| {
        if key == gdk::Key::Escape {
            key_ui.window.close();
            return Propagation::Stop;
        }
        if key == gdk::Key::Down && key_ui.search.has_focus() {
            focus_first_row(&key_ui);
            return Propagation::Stop;
        }
        if key == gdk::Key::r && modifiers.contains(gdk::ModifierType::CONTROL_MASK) {
            refresh_windows(&key_ui, &key_store);
            return Propagation::Stop;
        }
        Propagation::Proceed
    });
    ui.window.add_controller(keys);
}

fn refresh_windows(ui: &Ui, store: &WindowStore) {
    if !ui.refresh.is_sensitive() {
        return;
    }
    ui.refresh.set_sensitive(false);
    ui.retry.set_sensitive(false);
    ui.count.set_text("SYNCING NIRI WINDOWS");
    ui.stack.set_visible_child_name(STATE_LOADING);

    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(niri::load_windows());
    });

    let poll_ui = ui.clone();
    let poll_store = store.clone();
    glib::timeout_add_local(Duration::from_millis(16), move || {
        match receiver.try_recv() {
            Ok(Ok(windows)) => {
                poll_store.replace(windows);
                render_windows(&poll_ui, &poll_store.borrow());
            }
            Ok(Err(error)) => {
                show_error(&poll_ui, "NIRI SYNC ERROR", &error.to_string());
            }
            Err(TryRecvError::Empty) => return ControlFlow::Continue,
            Err(TryRecvError::Disconnected) => {
                show_error(
                    &poll_ui,
                    "NIRI SYNC ERROR",
                    "后台读取任务意外结束，请重试。",
                );
            }
        }

        poll_ui.refresh.set_sensitive(true);
        poll_ui.retry.set_sensitive(true);
        ControlFlow::Break
    });
}

fn render_windows(ui: &Ui, windows: &[WindowInfo]) {
    while let Some(child) = ui.list.first_child() {
        ui.list.remove(&child);
    }

    let query = ui.search.text();
    let matches = windows
        .iter()
        .filter(|window| window.matches_query(query.as_str()))
        .collect::<Vec<_>>();
    let now_micros = u64::try_from(glib::monotonic_time()).unwrap_or_default();

    for (rank, window) in matches.iter().enumerate() {
        ui.list.append(&window_row::build(window, rank, now_micros));
    }

    if matches.is_empty() {
        show_empty(ui, windows.is_empty(), query.as_str(), windows.len());
        return;
    }

    let count = if query.trim().is_empty() {
        format!("{:02} WINDOWS  /  RECENT FIRST", matches.len())
    } else {
        format!(
            "{:02} MATCHES  /  {:02} TOTAL",
            matches.len(),
            windows.len()
        )
    };
    ui.count.set_text(&count);
    ui.stack.set_visible_child_name(STATE_LIST);
    if let Some(first) = ui.list.row_at_index(0) {
        ui.list.select_row(Some(&first));
    }
}

fn show_empty(ui: &Ui, no_windows: bool, query: &str, total: usize) {
    if no_windows {
        ui.empty_title.set_text("NO OTHER WINDOWS");
        ui.empty_detail
            .set_text("当前焦点窗口已隐藏；打开另一个窗口后刷新即可。");
        ui.count.set_text("00 WINDOWS  /  CURRENT HIDDEN");
    } else {
        ui.empty_title.set_text("NO MATCHING WINDOWS");
        ui.empty_detail
            .set_text(&format!("没有标题或标识匹配“{}”。", query.trim()));
        ui.count
            .set_text(&format!("00 MATCHES  /  {total:02} TOTAL"));
    }
    ui.stack.set_visible_child_name(STATE_EMPTY);
}

fn show_error(ui: &Ui, title: &str, detail: &str) {
    ui.error_title.set_text(title);
    ui.error_detail.set_text(detail);
    ui.count.set_text("NIRI IPC ERROR");
    ui.stack.set_visible_child_name(STATE_ERROR);
}

fn activate_first_result(ui: &Ui) {
    if let Some(row) = ui.list.row_at_index(0)
        && let Some(id) = window_row::id(&row)
    {
        activate_window(ui, id);
    }
}

fn focus_first_row(ui: &Ui) {
    if let Some(row) = ui.list.row_at_index(0) {
        ui.list.select_row(Some(&row));
        row.grab_focus();
    }
}

fn activate_window(ui: &Ui, id: u64) {
    match niri::focus_window(id) {
        Ok(()) => ui.window.close(),
        Err(error) => show_error(
            ui,
            &format!("FOCUS ERROR / WIN {id}"),
            &format!("目标窗口可能已经关闭。{error}"),
        ),
    }
}
