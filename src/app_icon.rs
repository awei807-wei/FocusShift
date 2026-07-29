use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use gtk::prelude::*;
use gtk::{Align, Image};

thread_local! {
    static DESKTOP_ICONS: Vec<DesktopIcon> = load_desktop_icons();
}

#[derive(Debug)]
struct DesktopIcon {
    desktop_id: String,
    startup_wm_class: Option<String>,
    icon: String,
}

/// Builds an application image from the matching desktop entry or GTK icon theme.
pub(crate) fn build(app_id: Option<&str>) -> Image {
    let icon = app_id.and_then(desktop_icon).map_or_else(
        || {
            let icon_name = app_id
                .and_then(available_icon_name)
                .unwrap_or_else(|| "application-x-executable-symbolic".to_owned());
            Image::from_icon_name(&icon_name)
        },
        |icon| {
            if Path::new(&icon).is_absolute() {
                Image::from_file(icon)
            } else {
                Image::from_icon_name(&icon)
            }
        },
    );
    icon.add_css_class("app-icon");
    icon.set_pixel_size(22);
    icon.set_valign(Align::Center);
    icon.set_tooltip_text(Some(app_id.unwrap_or("未知应用")));
    icon
}

fn desktop_icon(app_id: &str) -> Option<String> {
    DESKTOP_ICONS.with(|icons| {
        icons
            .iter()
            .find(|entry| {
                same_app_identifier(app_id, &entry.desktop_id)
                    || entry
                        .startup_wm_class
                        .as_deref()
                        .is_some_and(|class| same_app_identifier(app_id, class))
            })
            .map(|entry| entry.icon.clone())
    })
}

fn load_desktop_icons() -> Vec<DesktopIcon> {
    desktop_application_dirs()
        .into_iter()
        .filter_map(|directory| fs::read_dir(directory).ok())
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "desktop")
        })
        .filter_map(|path| parse_desktop_icon(&path))
        .collect()
}

fn desktop_application_dirs() -> Vec<PathBuf> {
    let mut directories = Vec::new();
    if let Some(data_home) = env::var_os("XDG_DATA_HOME") {
        push_unique_path(
            &mut directories,
            PathBuf::from(data_home).join("applications"),
        );
    } else if let Some(home) = env::var_os("HOME") {
        let home = PathBuf::from(home);
        push_unique_path(&mut directories, home.join(".local/share/applications"));
        push_unique_path(
            &mut directories,
            home.join(".local/share/flatpak/exports/share/applications"),
        );
    }

    let data_dirs =
        env::var_os("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    for data_dir in env::split_paths(&data_dirs) {
        push_unique_path(&mut directories, data_dir.join("applications"));
    }
    push_unique_path(
        &mut directories,
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    );
    directories
}

fn push_unique_path(paths: &mut Vec<PathBuf>, path: PathBuf) {
    if !paths.contains(&path) {
        paths.push(path);
    }
}

fn parse_desktop_icon(path: &Path) -> Option<DesktopIcon> {
    let source = fs::read_to_string(path).ok()?;
    let mut in_desktop_entry = false;
    let mut startup_wm_class = None;
    let mut icon = None;

    for line in source.lines().map(str::trim) {
        if line.starts_with('[') {
            in_desktop_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key {
            "StartupWMClass" => startup_wm_class = non_empty(value),
            "Icon" => icon = non_empty(value),
            _ => {}
        }
    }

    Some(DesktopIcon {
        desktop_id: path.file_stem()?.to_str()?.to_owned(),
        startup_wm_class,
        icon: icon?,
    })
}

fn non_empty(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn available_icon_name(app_id: &str) -> Option<String> {
    let display = gtk::gdk::Display::default()?;
    let theme = gtk::IconTheme::for_display(&display);
    icon_name_candidates(app_id)
        .into_iter()
        .find(|candidate| theme.has_icon(candidate))
}

fn icon_name_candidates(app_id: &str) -> Vec<String> {
    let app_id = normalize_app_identifier(app_id);
    let mut candidates = Vec::new();
    push_icon_candidate(&mut candidates, app_id);
    push_icon_candidate(&mut candidates, &app_id.to_lowercase());

    if let Some(last_segment) = app_id.rsplit('.').next() {
        push_icon_candidate(&mut candidates, last_segment);
        push_icon_candidate(&mut candidates, &last_segment.to_lowercase());
    }

    candidates
}

fn push_icon_candidate(candidates: &mut Vec<String>, candidate: &str) {
    if !candidate.is_empty() && !candidates.iter().any(|value| value == candidate) {
        candidates.push(candidate.to_owned());
    }
}

fn same_app_identifier(left: &str, right: &str) -> bool {
    normalize_app_identifier(left).eq_ignore_ascii_case(normalize_app_identifier(right))
}

fn normalize_app_identifier(value: &str) -> &str {
    value.trim().trim_end_matches(".desktop")
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{icon_name_candidates, parse_desktop_icon, same_app_identifier};

    #[test]
    fn should_try_desktop_id_and_common_icon_name_variants() {
        assert_eq!(
            icon_name_candidates("org.gnome.Nautilus.desktop"),
            [
                "org.gnome.Nautilus",
                "org.gnome.nautilus",
                "Nautilus",
                "nautilus"
            ]
        );
        assert_eq!(icon_name_candidates("kitty"), ["kitty"]);
    }

    #[test]
    fn should_match_niri_app_ids_to_desktop_entries_case_insensitively() {
        assert!(same_app_identifier("Feishu", "feishu.desktop"));
        assert!(same_app_identifier("wpsoffice", "wpsoffice.desktop"));
        assert!(!same_app_identifier("QQ", "org.telegram.desktop"));
    }

    #[test]
    fn should_read_startup_class_and_icon_from_desktop_entry() {
        let path = std::env::temp_dir().join(format!(
            "focus-shift-app-icon-{}.desktop",
            std::process::id()
        ));
        fs::write(
            &path,
            "[Desktop Entry]\nName=WPS Office\nIcon=wps-office\nStartupWMClass=wpsoffice\n",
        )
        .expect("fixture should be writable");

        let entry = parse_desktop_icon(&path).expect("desktop entry should parse");
        fs::remove_file(path).expect("fixture should be removable");

        assert_eq!(entry.icon, "wps-office");
        assert_eq!(entry.startup_wm_class.as_deref(), Some("wpsoffice"));
    }
}
