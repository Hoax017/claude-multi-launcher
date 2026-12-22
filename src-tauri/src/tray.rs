use std::time::Duration;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::image::Image;
use tauri::{AppHandle, Emitter, Manager};

use crate::account::AccountInfo;
use crate::i18n::{tray_strings, TrayStrings};
use crate::profiles::{Profile, ProfileStatus};
use crate::AppState;

pub const TRAY_ID: &str = "main-tray";
const PROFILE_ID_PREFIX: &str = "profile:";
const MENU_EMPTY_PROFILES: &str = "empty-profiles";
const MENU_SWITCH_NEXT: &str = "switch-next";
const MENU_OPEN_WINDOW: &str = "open-window";
const MENU_QUIT: &str = "quit";

/// Comparable view of what the UI shows: id, name, PID, CLI flag, usage,
/// signed-in accounts (Desktop, CLI).
pub type StatusSnapshot = Vec<(
    String,
    String,
    Option<u32>,
    bool,
    Option<crate::usage::PlanUsage>,
    (Option<AccountInfo>, Option<AccountInfo>),
)>;

/// Formats a profile row in the System Tray menu with a live status indicator.
pub fn format_profile_menu_label(profile: &Profile, s: &TrayStrings) -> String {
    match profile.status {
        ProfileStatus::Running { pid } => {
            format!("🟢 {} ({}, PID {})", profile.name, s.running, pid)
        }
        ProfileStatus::Stopped => format!("⚪ {} ({})", profile.name, s.stopped),
    }
}

/// Tray icon tooltip: one line per profile with its plan usage.
/// Windows truncates tray tooltips to 127 characters.
pub fn format_tray_tooltip(profiles: &[Profile], s: &TrayStrings) -> String {
    let mut text = String::from("Claude Launcher");
    for p in profiles {
        let line = match p.usage {
            Some(u) => format!(
                "\n{}: {} {}% · {} {}%",
                p.name, s.five_hours, u.five_hour, s.seven_days, u.seven_day
            ),
            None => format!("\n{}: {}", p.name, s.usage_unknown),
        };
        if text.chars().count() + line.chars().count() > 127 {
            break;
        }
        text.push_str(&line);
    }
    text
}

pub fn profile_menu_id(profile_id: &str) -> String {
    format!("{PROFILE_ID_PREFIX}{profile_id}")
}

pub fn parse_profile_menu_id(menu_id: &str) -> Option<&str> {
    menu_id.strip_prefix(PROFILE_ID_PREFIX)
}

/// Computes the next profile ID to activate when switching accounts.
pub fn pick_next_profile_id(
    profiles: &[Profile],
    current_or_last_id: Option<&str>,
) -> Option<String> {
    if profiles.is_empty() {
        return None;
    }

    let current_index = current_or_last_id
        .and_then(|target| profiles.iter().position(|p| p.id == target))
        .or_else(|| {
            profiles
                .iter()
                .position(|p| matches!(p.status, ProfileStatus::Running { .. }))
        });

    let next_index = match current_index {
        Some(idx) => (idx + 1) % profiles.len(),
        None => 0,
    };

    Some(profiles[next_index].id.clone())
}

/// Builds a compact comparable snapshot of profiles and their running PIDs.
pub fn snapshot_profiles(profiles: &[Profile]) -> StatusSnapshot {
    profiles
        .iter()
        .map(|p| {
            let pid = match p.status {
                ProfileStatus::Running { pid } => Some(pid),
                ProfileStatus::Stopped => None,
            };
            (
                p.id.clone(),
                p.name.clone(),
                pid,
                p.cli_running,
                p.usage,
                (p.desktop_account.clone(), p.cli_account.clone()),
            )
        })
        .collect()
}

/// Live profiles plus the UI language code, read under one store lock.
fn collect_live_profiles(app: &AppHandle) -> Result<(Vec<Profile>, String), String> {
    let state = app.state::<AppState>();
    let mut store = state
        .store
        .lock()
        .map_err(|_| "Profile store lock poisoned.".to_string())?;
    // Picks up profiles created with the `claude-launcher` terminal command;
    // the snapshot change below then refreshes the tray and the window.
    store.reload_if_changed();
    let mut tracker = state
        .tracker
        .lock()
        .map_err(|_| "Process tracker lock poisoned.".to_string())?;
    let mut profiles = store.list_profiles().to_vec();
    tracker.apply_statuses(&mut profiles);
    Ok((profiles, store.settings().language.clone()))
}

fn build_tray_menu(
    app: &AppHandle,
    profiles: &[Profile],
    s: &TrayStrings,
) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;

    let open_item = MenuItem::with_id(
        app,
        MENU_OPEN_WINDOW,
        s.open_manager,
        true,
        None::<&str>,
    )?;
    menu.append(&open_item)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;

    if profiles.is_empty() {
        let empty_item = MenuItem::with_id(
            app,
            MENU_EMPTY_PROFILES,
            s.no_profiles,
            false,
            None::<&str>,
        )?;
        menu.append(&empty_item)?;
    } else {
        for profile in profiles {
            let item = MenuItem::with_id(
                app,
                profile_menu_id(&profile.id),
                format_profile_menu_label(profile, s),
                true,
                None::<&str>,
            )?;
            menu.append(&item)?;
        }
    }

    menu.append(&PredefinedMenuItem::separator(app)?)?;

    let switch_item = MenuItem::with_id(
        app,
        MENU_SWITCH_NEXT,
        s.switch_next,
        !profiles.is_empty(),
        None::<&str>,
    )?;
    menu.append(&switch_item)?;

    menu.append(&PredefinedMenuItem::separator(app)?)?;

    let quit_item = MenuItem::with_id(app, MENU_QUIT, s.quit, true, None::<&str>)?;
    menu.append(&quit_item)?;

    Ok(menu)
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Rebuilds the System Tray menu from the current profiles and live PID statuses.
pub fn refresh_tray(app: &AppHandle) -> Result<StatusSnapshot, String> {
    let (profiles, lang) = collect_live_profiles(app)?;
    let snapshot = snapshot_profiles(&profiles);
    let s = tray_strings(&lang);

    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let menu = build_tray_menu(app, &profiles, s).map_err(|e| e.to_string())?;
        tray.set_menu(Some(menu)).map_err(|e| e.to_string())?;
        let _ = tray.set_tooltip(Some(format_tray_tooltip(&profiles, s)));
    }

    Ok(snapshot)
}

fn launch_profile_from_tray(app: &AppHandle, profile_id: &str) {
    let state = app.state::<AppState>();
    let launch_outcome = {
        let store_guard = state.store.lock();
        let tracker_guard = state.tracker.lock();
        match (store_guard, tracker_guard) {
            (Ok(store), Ok(mut tracker)) => {
                if let Err(err) = crate::sync::sync_target_profile_if_configured(&store, profile_id) {
                    eprintln!("[tray] Sync skipped for '{profile_id}': {err}");
                }
                Some(tracker.launch_profile(&store, profile_id))
            }
            _ => None,
        }
    };

    if let Some(Err(err)) = launch_outcome {
        eprintln!("[tray] Launch failed for '{profile_id}': {err}");
        let _ = app.emit("tray-error", err.to_string());
    }

    let _ = refresh_tray(app);
    let _ = app.emit("profiles-status-changed", ());
}

fn switch_next_from_tray(app: &AppHandle) {
    let state = app.state::<AppState>();
    let next_id = {
        let store_guard = state.store.lock();
        let tracker_guard = state.tracker.lock();
        match (store_guard, tracker_guard) {
            (Ok(store), Ok(mut tracker)) => {
                let mut profiles = store.list_profiles().to_vec();
                tracker.apply_statuses(&mut profiles);
                let last_active = tracker.last_active_profile_id().map(str::to_string);
                pick_next_profile_id(&profiles, last_active.as_deref())
            }
            _ => None,
        }
    };

    if let Some(profile_id) = next_id {
        launch_profile_from_tray(app, &profile_id);
    }
}

/// Debug builds only: draws an orange dot in the bottom-right corner of the
/// tray icon, cut out from it by a transparent ring, so the dev launcher is
/// told apart from the installed one. Release builds keep the icon as is.
fn mark_dev_build(icon: Image<'static>) -> Image<'static> {
    if !cfg!(debug_assertions) {
        return icon;
    }
    let (w, h) = (icon.width(), icon.height());
    let mut rgba = icon.rgba().to_vec();
    let side = w.min(h) as f32;
    let radius = side * 0.24;
    let ring = side * 0.07;
    let (cx, cy) = (w as f32 - radius - 0.5, h as f32 - radius - 0.5);
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let i = ((y * w + x) * 4) as usize;
            if dist <= radius {
                rgba[i..i + 4].copy_from_slice(&[0xF5, 0x9E, 0x0B, 0xFF]);
            } else if dist <= radius + ring {
                rgba[i + 3] = 0;
            }
        }
    }
    Image::new_owned(rgba, w, h)
}

/// Initializes the System Tray icon, dynamic menu, click handlers, and status polling.
pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let (profiles, lang) = collect_live_profiles(app).unwrap_or_default();
    let initial_snapshot = snapshot_profiles(&profiles);
    let strings = tray_strings(&lang);
    let menu = build_tray_menu(app, &profiles, strings)?;
    let builder = TrayIconBuilder::with_id(TRAY_ID);
    // macOS menu bar: monochrome template icon, tinted by the system for
    // light and dark menu bars.
    #[cfg(target_os = "macos")]
    let builder = builder.icon_templated(mark_dev_build(tauri::include_image!("icons/tray-template@2x.png")));
    #[cfg(not(target_os = "macos"))]
    let builder = builder.icon(mark_dev_build(tauri::include_image!("icons/tray.png")));

    builder
        .tooltip(format_tray_tooltip(&profiles, strings))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            // Left click: custom popup. Right click keeps the native menu.
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                position,
                rect,
                ..
            } = event
            {
                crate::tray_popup::toggle_popup(tray.app_handle(), position, rect);
            }
        })
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            if let Some(profile_id) = parse_profile_menu_id(id) {
                launch_profile_from_tray(app, profile_id);
                return;
            }

            match id {
                MENU_SWITCH_NEXT => switch_next_from_tray(app),
                MENU_OPEN_WINDOW => show_main_window(app),
                MENU_QUIT => app.exit(0),
                _ => {}
            }
        })
        .build(app)?;

    // Windows 11 hides new tray icons in the overflow area: pin ours once.
    std::thread::spawn(|| {
        for _ in 0..10 {
            std::thread::sleep(Duration::from_secs(2));
            if promote_tray_icon_once() {
                break;
            }
        }
    });

    let app_handle = app.clone();
    std::thread::spawn(move || {
        let mut last_snapshot = initial_snapshot;
        loop {
            std::thread::sleep(Duration::from_secs(3));
            let Ok((current, lang)) = collect_live_profiles(&app_handle) else {
                continue;
            };
            let current_snapshot = snapshot_profiles(&current);
            if current_snapshot != last_snapshot {
                last_snapshot = current_snapshot;
                if let Some(tray) = app_handle.tray_by_id(TRAY_ID) {
                    let s = tray_strings(&lang);
                    if let Ok(menu) = build_tray_menu(&app_handle, &current, s) {
                        let _ = tray.set_menu(Some(menu));
                        let _ = tray.set_tooltip(Some(format_tray_tooltip(&current, s)));
                    }
                }
                let _ = app_handle.emit("profiles-status-changed", ());
            }
        }
    });

    Ok(())
}

/// Shows the tray icon directly in the Windows 11 taskbar instead of the
/// hidden overflow area, unless the user already chose a setting for it.
///
/// Explorer registers each tray icon under `HKCU\Control Panel\NotifyIconSettings`
/// shortly after it appears. `IsPromoted` is absent until the user decides;
/// we only fill it in that case, so hiding the icon later is respected.
/// Returns true once the entry was found (whether or not it was changed).
#[cfg(windows)]
fn promote_tray_icon_once() -> bool {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};
    use winreg::RegKey;

    let Ok(exe) = std::env::current_exe() else {
        return true;
    };
    let exe = exe.to_string_lossy().to_lowercase();
    let Ok(root) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags("Control Panel\\NotifyIconSettings", KEY_READ)
    else {
        return false;
    };

    for name in root.enum_keys().flatten() {
        let Ok(key) = root.open_subkey_with_flags(&name, KEY_READ | KEY_SET_VALUE) else {
            continue;
        };
        let Ok(path) = key.get_value::<String, _>("ExecutablePath") else {
            continue;
        };
        if path.to_lowercase() != exe {
            continue;
        }
        if key.get_raw_value("IsPromoted").is_err() {
            let _ = key.set_value("IsPromoted", &1u32);
        }
        return true;
    }
    false
}

#[cfg(not(windows))]
fn promote_tray_icon_once() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn sample_profile(id: &str, name: &str, status: ProfileStatus) -> Profile {
        Profile {
            id: id.to_string(),
            name: name.to_string(),
            badge_color: "#D97757".to_string(),
            app_data_dir: PathBuf::from(format!("C:\\temp\\{id}\\appdata")),
            claude_config_dir: PathBuf::from(format!("C:\\temp\\{id}\\claude-config")),
            status,
            cli_running: false,
            desktop_version: None,
            pending_update: None,
            usage: None,
            desktop_account: None,
            cli_account: None,
            cli_recent_dirs: Vec::new(),
            env_vars: Default::default(),
            env_apply_to_desktop: false,
        }
    }

    #[test]
    fn formats_labels_and_parses_profile_menu_ids() {
        let running = sample_profile("pro-1", "Perso", ProfileStatus::Running { pid: 4242 });
        let stopped = sample_profile("pro-2", "Travail", ProfileStatus::Stopped);

        let fr = tray_strings("fr");
        assert_eq!(
            format_profile_menu_label(&running, fr),
            "🟢 Perso (Ouvert, PID 4242)"
        );
        assert_eq!(format_profile_menu_label(&stopped, fr), "⚪ Travail (Fermé)");
        let en = tray_strings("en");
        assert_eq!(
            format_profile_menu_label(&running, en),
            "🟢 Perso (Open, PID 4242)"
        );

        let menu_id = profile_menu_id("pro-1");
        assert_eq!(menu_id, "profile:pro-1");
        assert_eq!(parse_profile_menu_id(&menu_id), Some("pro-1"));
        assert_eq!(parse_profile_menu_id("quit"), None);
    }

    #[test]
    fn picks_next_profile_in_round_robin_order() {
        let profiles = vec![
            sample_profile("p1", "Pro 1", ProfileStatus::Stopped),
            sample_profile("p2", "Pro 2", ProfileStatus::Running { pid: 100 }),
            sample_profile("p3", "Pro 3", ProfileStatus::Stopped),
        ];

        // Uses last active ID when provided.
        assert_eq!(
            pick_next_profile_id(&profiles, Some("p2")).as_deref(),
            Some("p3")
        );
        // Wraps around from last profile to first.
        assert_eq!(
            pick_next_profile_id(&profiles, Some("p3")).as_deref(),
            Some("p1")
        );
        // Falls back to first running profile when no last active ID is recorded.
        assert_eq!(
            pick_next_profile_id(&profiles, None).as_deref(),
            Some("p3")
        );
        // Empty list returns None.
        assert_eq!(pick_next_profile_id(&[], None), None);
    }
}
