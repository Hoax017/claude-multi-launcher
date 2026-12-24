pub mod account;
pub mod cli;
pub mod cli_path;
pub mod conversations;
pub mod default_install;
pub mod folder_lock;
pub mod i18n;
pub mod import_check;
pub mod launcher;
pub mod process_scan;
pub mod profiles;
pub mod sync;
pub mod tray;
pub mod tray_popup;
pub mod usage;
pub mod profile_bundle;
pub mod window_blur;
pub mod window_icon;

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};

use launcher::{detect_claude_executable, LaunchResult, ProcessTracker};
use profiles::{
    apply_launch_at_startup, detect_existing_session, AppPaths, AppSettings, CreateProfileInput,
    ExistingSessionInfo, ImportResult, ImportSources, Profile, ProfileStatus, ProfileStore, UpdateProfileInput,
};
use sync::{sync_all_profiles, sync_target_profile_if_configured, SyncReport};

pub struct AppState {
    pub store: Mutex<ProfileStore>,
    pub tracker: Mutex<ProcessTracker>,
}

/// Locks the profile store, first reloading `profiles.json` if another
/// process (the `claude-launcher` terminal command) changed it, so the app
/// never overwrites a profile created there.
fn lock_store<'a>(state: &'a State<'_, AppState>) -> Result<MutexGuard<'a, ProfileStore>, String> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| "Internal error: profile store lock poisoned.".to_string())?;
    store.reload_if_changed();
    Ok(store)
}

fn lock_tracker<'a>(
    state: &'a State<'_, AppState>,
) -> Result<MutexGuard<'a, ProcessTracker>, String> {
    state
        .tracker
        .lock()
        .map_err(|_| "Internal error: process tracker lock poisoned.".to_string())
}

/// Opens a release page or installer of this project in the default browser.
/// Only links to the project's GitHub releases are accepted.
#[tauri::command]
fn open_release_url(url: String) -> Result<(), String> {
    const ALLOWED: &str = "https://github.com/Hoax017/claude-multi-launcher/releases";
    if !url.starts_with(ALLOWED) || url.chars().any(|c| c.is_whitespace() || c == '"') {
        return Err("URL not allowed".into());
    }
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(windows)]
    let mut command = {
        use std::os::windows::process::CommandExt;
        let mut c = std::process::Command::new("rundll32");
        c.args(["url.dll,FileProtocolHandler"]);
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        c
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    command.arg(&url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Live backdrop blur for the main window (macOS); used by the dev tuning panel.
#[tauri::command]
fn set_window_blur(window: tauri::WebviewWindow, radius: i32) {
    #[cfg(target_os = "macos")]
    {
        let target = window.clone();
        let _ = window.run_on_main_thread(move || window_blur::apply(&target, radius.clamp(0, 100)));
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (window, radius);
}

#[tauri::command]
fn get_app_paths(state: State<'_, AppState>) -> Result<AppPaths, String> {
    let store = lock_store(&state)?;
    Ok(store.app_paths())
}

#[tauri::command]
fn list_profiles(state: State<'_, AppState>) -> Result<Vec<Profile>, String> {
    let store = lock_store(&state)?;
    let mut tracker = lock_tracker(&state)?;
    let mut profiles = store.list_profiles().to_vec();
    tracker.apply_statuses(&mut profiles);
    for profile in &mut profiles {
        profile.pending_update = profile_bundle::pending_update(store.base_dir(), &profile.id);
    }
    Ok(profiles)
}

fn relaunch_profile(app: &AppHandle, profile_id: &str) {
    let state = app.state::<AppState>();
    let Ok(store) = state.store.lock() else {
        return;
    };
    let Ok(mut tracker) = state.tracker.lock() else {
        return;
    };
    let _ = tracker.launch_profile(&store, profile_id);
}

/// Installs the Claude update already downloaded for a profile: quits every
/// instance of the profile's app copy (Claude's own installer waits for that),
/// then relaunches the profile once the copy runs the new version.
#[tauri::command]
fn apply_profile_update(
    app: AppHandle,
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<String, String> {
    let (base, version) = {
        let store = lock_store(&state)?;
        let version = profile_bundle::pending_update(store.base_dir(), &profile_id)
            .ok_or_else(|| "No update is waiting for this profile.".to_string())?;
        (store.base_dir().to_path_buf(), version)
    };
    let dir = profile_bundle::profile_bundle_dir(&base, &profile_id);
    #[cfg(unix)]
    for pid in process_scan::ProcessScan::take().pids_under(&dir) {
        // SAFETY: plain signal to a process of the profile's app copy.
        unsafe {
            libc::kill(pid as i32, libc::SIGTERM);
        }
    }
    let target = version.clone();
    std::thread::spawn(move || {
        let installed = (0..120).any(|_| {
            std::thread::sleep(std::time::Duration::from_secs(1));
            profile_bundle::clone_version(&base, &profile_id).as_deref() == Some(target.as_str())
        });
        if installed {
            relaunch_profile(&app, &profile_id);
        }
        let _ = tray::refresh_tray(&app);
        let _ = app.emit("profile-update-finished", &profile_id);
        let _ = app.emit("profiles-status-changed", ());
    });
    Ok(version)
}

#[tauri::command]
fn create_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    input: CreateProfileInput,
) -> Result<Profile, String> {
    let created = {
        let mut store = lock_store(&state)?;
        let created = store.create_profile(input).map_err(|e| e.to_string())?;
        if let Some(job) = launcher::profile_bundle_job(&store, &created) {
            std::thread::spawn(job);
        }
        created
    };
    let _ = tray::refresh_tray(&app);
    let _ = app.emit("profiles-status-changed", ());
    Ok(created)
}

#[tauri::command]
fn update_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    input: UpdateProfileInput,
) -> Result<Profile, String> {
    let updated = {
        let mut store = lock_store(&state)?;
        let mut tracker = lock_tracker(&state)?;
        let mut profile = store.update_profile(input).map_err(|e| e.to_string())?;
        profile.status = tracker.status(&profile.id);
        profile_bundle::refresh_icon(store.base_dir(), &profile.id, &profile.badge_color);
        profile
    };
    let _ = tray::refresh_tray(&app);
    let _ = app.emit("profiles-status-changed", ());
    Ok(updated)
}

#[tauri::command]
fn delete_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    delete_files: bool,
) -> Result<(), String> {
    {
        let mut store = lock_store(&state)?;
        let mut tracker = lock_tracker(&state)?;
        if matches!(tracker.status(&id), ProfileStatus::Running { .. }) {
            return Err(
                "Cannot delete a running profile. Stop its instance first."
                    .to_string(),
            );
        }
        store
            .delete_profile(&id, delete_files)
            .map_err(|e| e.to_string())?;
        // The clone is a cache: removed even when the profile files are kept.
        profile_bundle::remove(store.base_dir(), &id);
    }
    let _ = tray::refresh_tray(&app);
    let _ = app.emit("profiles-status-changed", ());
    Ok(())
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let store = lock_store(&state)?;
    Ok(store.settings().clone())
}

#[tauri::command]
fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let (updated, language_changed) = {
        let mut store = lock_store(&state)?;
        let prev = store.settings().clone();
        let updated = store.update_settings(settings).map_err(|e| e.to_string())?;
        if updated.launch_at_startup != prev.launch_at_startup {
            apply_launch_at_startup(updated.launch_at_startup)?;
        }
        let language_changed = updated.language != prev.language;
        usage::set_live_enabled(updated.live_usage);
        (updated, language_changed)
    };
    if language_changed {
        // Store lock released above: refresh_tray locks it again.
        let _ = tray::refresh_tray(&app);
    }
    let _ = app.emit("settings-changed", &updated);
    Ok(updated)
}

#[tauri::command]
fn detect_existing_session_info() -> ExistingSessionInfo {
    detect_existing_session()
}

#[tauri::command]
fn inspect_import_source(path: PathBuf, kind: import_check::SourceKind) -> import_check::SourceInspection {
    import_check::inspect_source(&path, kind)
}

#[tauri::command]
async fn close_claude_using_folder(path: PathBuf) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || folder_lock::close_claude_using_folder(&path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn show_main_window(app: AppHandle) {
    tray_popup::hide_popup(&app, false);
    tray::show_main_window(&app);
}

#[tauri::command]
fn hide_tray_popup(app: AppHandle) {
    tray_popup::hide_popup(&app, false);
}

#[tauri::command]
fn resize_tray_popup(app: AppHandle, height: f64) -> Result<(), String> {
    tray_popup::resize_popup(&app, height)
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn import_existing_account(
    app: AppHandle,
    state: State<'_, AppState>,
    input: CreateProfileInput,
    sources: Option<ImportSources>,
) -> Result<ImportResult, String> {
    let imported = {
        let mut store = lock_store(&state)?;
        store
            .import_existing_account(input, sources)
            .map_err(|e| e.to_string())?
    };
    let _ = tray::refresh_tray(&app);
    let _ = app.emit("profiles-status-changed", ());
    Ok(imported)
}

#[tauri::command]
fn detect_claude_path() -> Option<PathBuf> {
    detect_claude_executable()
}

#[tauri::command]
fn launch_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<LaunchResult, String> {
    let result = {
        let store = lock_store(&state)?;
        let mut tracker = lock_tracker(&state)?;
        sync_target_profile_if_configured(&store, &profile_id).map_err(|e| e.to_string())?;
        tracker
            .launch_profile(&store, &profile_id)
            .map_err(|e| e.to_string())?
    };
    let _ = tray::refresh_tray(&app);
    let _ = app.emit("profiles-status-changed", ());
    Ok(result)
}

#[tauri::command]
fn stop_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<ProfileStatus, String> {
    let status = {
        let mut tracker = lock_tracker(&state)?;
        tracker.stop_profile(&profile_id).map_err(|e| e.to_string())?
    };
    let _ = tray::refresh_tray(&app);
    let _ = app.emit("profiles-status-changed", ());
    Ok(status)
}

#[tauri::command]
fn focus_profile(state: State<'_, AppState>, profile_id: String) -> Result<bool, String> {
    let mut tracker = lock_tracker(&state)?;
    tracker
        .focus_profile(&profile_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn launch_profile_cli(
    app: AppHandle,
    state: State<'_, AppState>,
    profile_id: String,
    cwd: Option<PathBuf>,
) -> Result<(), String> {
    if profile_id == conversations::DEFAULT_SOURCE_ID {
        launcher::launch_cli(None, cwd.as_deref())?;
    } else {
        let mut store = lock_store(&state)?;
        let profile = store
            .get_profile(&profile_id)
            .ok_or_else(|| format!("Profile not found: {profile_id}"))?;
        launcher::launch_cli(Some(profile), cwd.as_deref())?;
        if let Some(dir) = cwd.as_deref() {
            store
                .record_cli_dir(&profile_id, dir)
                .map_err(|e| e.to_string())?;
        }
    }
    let _ = app.emit("profiles-status-changed", ());
    Ok(())
}

#[tauri::command]
fn update_profile_env(
    app: AppHandle,
    state: State<'_, AppState>,
    profile_id: String,
    env_vars: std::collections::BTreeMap<String, String>,
    apply_to_desktop: bool,
) -> Result<Profile, String> {
    let updated = lock_store(&state)?
        .set_profile_env(&profile_id, env_vars, apply_to_desktop)
        .map_err(|e| e.to_string())?;
    let _ = app.emit("profiles-status-changed", ());
    Ok(updated)
}

#[tauri::command]
fn get_profile_status(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<ProfileStatus, String> {
    let store = lock_store(&state)?;
    if store.get_profile(&profile_id).is_none() {
        return Err(format!("Profile not found: {profile_id}"));
    }
    let mut tracker = lock_tracker(&state)?;
    Ok(tracker.status(&profile_id))
}

#[tauri::command]
fn switch_to_next_profile(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<LaunchResult, String> {
    let result = {
        let store = lock_store(&state)?;
        let mut tracker = lock_tracker(&state)?;
        let mut profiles = store.list_profiles().to_vec();
        tracker.apply_statuses(&mut profiles);
        let last_active = tracker.last_active_profile_id().map(str::to_string);
        let next_id = tray::pick_next_profile_id(&profiles, last_active.as_deref())
            .ok_or_else(|| "No profile configured to launch.".to_string())?;
        sync_target_profile_if_configured(&store, &next_id).map_err(|e| e.to_string())?;
        tracker
            .launch_profile(&store, &next_id)
            .map_err(|e| e.to_string())?
    };
    let _ = tray::refresh_tray(&app);
    let _ = app.emit("profiles-status-changed", ());
    Ok(result)
}

/// A profile, or the default installation (`DEFAULT_SOURCE_ID`).
fn session_source(
    state: &State<'_, AppState>,
    id: &str,
) -> Result<conversations::SessionSource, String> {
    if id == conversations::DEFAULT_SOURCE_ID {
        return conversations::SessionSource::default_install()
            .ok_or_else(|| "Default Claude installation not found.".to_string());
    }
    lock_store(state)?
        .get_profile(id)
        .map(conversations::SessionSource::from)
        .ok_or_else(|| format!("Profile not found: {id}"))
}

#[tauri::command]
async fn get_default_install(
    state: State<'_, AppState>,
) -> Result<Option<default_install::DefaultInstall>, String> {
    let settings = lock_store(&state)?.settings().clone();
    Ok(default_install::info(&settings))
}

#[tauri::command]
async fn stop_default_install(state: State<'_, AppState>) -> Result<(), String> {
    let settings = lock_store(&state)?.settings().clone();
    default_install::stop(&settings)
}

#[tauri::command]
async fn launch_default_install(state: State<'_, AppState>) -> Result<(), String> {
    let settings = lock_store(&state)?.settings().clone();
    default_install::launch(&settings)
}

#[tauri::command]
fn list_conversations(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Vec<conversations::ConversationSummary>, String> {
    let source = session_source(&state, &profile_id)?;
    let mut items = conversations::list_conversations(&source);
    if source.id == conversations::DEFAULT_SOURCE_ID {
        conversations::hide_profile_sessions(&mut items, lock_store(&state)?.list_profiles());
    }
    Ok(items)
}

#[tauri::command]
fn copy_conversation(
    state: State<'_, AppState>,
    source_profile_id: String,
    conversation_key: String,
    target_profile_ids: Vec<String>,
) -> Result<conversations::CopyConversationReport, String> {
    let source = session_source(&state, &source_profile_id)?;
    let mut targets: Vec<Profile> = lock_store(&state)?
        .list_profiles()
        .iter()
        .filter(|p| target_profile_ids.contains(&p.id))
        .cloned()
        .collect();
    if targets.is_empty() {
        return Err("No target profile selected.".into());
    }
    lock_tracker(&state)?.apply_statuses(&mut targets);
    conversations::copy_conversation(&source, &conversation_key, &targets)
}

/// Whether the `claude-launcher` terminal command is in the user's PATH.
///
/// Async: on macOS and Linux it may start the login shell (seconds), which
/// must not freeze the window.
#[tauri::command]
async fn get_cli_command_status() -> Result<cli_path::CliPathStatus, String> {
    tauri::async_runtime::spawn_blocking(cli_path::status)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn install_cli_command(state: State<'_, AppState>) -> Result<cli_path::CliPathStatus, String> {
    cli_path::install()?;
    lock_store(&state)?.set_cli_command_opt_out(false).map_err(|e| e.to_string())?;
    Ok(cli_path::status())
}

#[tauri::command]
async fn uninstall_cli_command(state: State<'_, AppState>) -> Result<cli_path::CliPathStatus, String> {
    cli_path::uninstall()?;
    lock_store(&state)?.set_cli_command_opt_out(true).map_err(|e| e.to_string())?;
    Ok(cli_path::status())
}

/// Puts the `claude-launcher` terminal command in place at launch, unless the
/// user removed it. In the background: checking the PATH may start a shell.
fn auto_install_cli_command(app: &AppHandle) {
    let opt_out = app
        .state::<AppState>()
        .store
        .lock()
        .map(|store| store.settings().cli_command_opt_out)
        .unwrap_or(true);
    if !opt_out {
        std::thread::spawn(|| {
            cli_path::auto_install();
        });
    }
}

#[tauri::command]
fn sync_profiles_config(state: State<'_, AppState>) -> Result<SyncReport, String> {
    let store = lock_store(&state)?;
    sync_all_profiles(&store).map_err(|e| e.to_string())
}

/// Opt-in live plan usage: asks Anthropic's usage endpoint for each profile
/// with a valid CLI token, every `usage::LIVE_INTERVAL` (see `usage`).
/// The tray loop notices the new values and refreshes the UI.
fn start_live_usage_loop(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last_fetch: std::collections::HashMap<String, std::time::Instant> =
            std::collections::HashMap::new();
        loop {
            let (enabled, profiles) = {
                let state = app.state::<AppState>();
                let Ok(store) = state.store.lock() else {
                    std::thread::sleep(std::time::Duration::from_secs(5));
                    continue;
                };
                (store.settings().live_usage, store.list_profiles().to_vec())
            };
            usage::set_live_enabled(enabled);
            if !enabled {
                last_fetch.clear();
            } else {
                for profile in &profiles {
                    let due = last_fetch
                        .get(&profile.id)
                        .is_none_or(|t| t.elapsed() >= usage::LIVE_INTERVAL);
                    if !due {
                        continue;
                    }
                    last_fetch.insert(profile.id.clone(), std::time::Instant::now());
                    let live = usage::cli_access_token(&profile.claude_config_dir)
                        .and_then(|token| usage::fetch_live_usage(&token).ok());
                    usage::store_live(&profile.id, live);
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
    });
}

/// Marks each running Claude Desktop profile with its badge color and name:
/// window, taskbar and tray icons, window title, tray tooltip
/// (Windows only, see `window_icon`).
#[cfg(windows)]
fn start_window_icon_loop(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(3));
        let profiles = {
            let state = app.state::<AppState>();
            let Ok(store) = state.store.lock() else { continue };
            store.list_profiles().to_vec()
        };
        let scan = process_scan::ProcessScan::take();
        for profile in &profiles {
            if let Some(pid) = scan.desktop_pid(&launcher::desktop_user_data_dir(profile)) {
                window_icon::apply_to_process(pid, &profile.id, &profile.badge_color, &profile.name);
            }
        }
        window_icon::prune_closed_windows();
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let store = ProfileStore::load_default().expect("Could not initialize profiles.json");

    tauri::Builder::default()
        // Must be registered first: a second launch (shortcut, Start menu,
        // Dock) exits right away and brings the running launcher to the front.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray_popup::hide_popup(app, false);
            tray::show_main_window(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(AppState {
            store: Mutex::new(store),
            tracker: Mutex::new(ProcessTracker::new()),
        })
        .setup(|app| {
            tray::setup_tray(app.handle())?;
            tray_popup::ensure_popup(app.handle())?;
            // The main window is transparent and undecorated. macOS draws the
            // shadow from the painted (rounded) area; Windows 11 draws it
            // around the window, which `window_blur::round_corners` asks DWM
            // to round.
            #[cfg(windows)]
            if let Some(main) = app.get_webview_window("main") {
                window_blur::round_corners(&main);
                let _ = main.set_shadow(true);
            }
            #[cfg(target_os = "macos")]
            if let Some(main) = app.get_webview_window("main") {
                let _ = main.set_shadow(true);
                let blur = app
                    .state::<AppState>()
                    .store
                    .lock()
                    .map(|store| store.settings().window_blur)
                    .unwrap_or(profiles::DEFAULT_WINDOW_BLUR);
                window_blur::apply(&main, i32::from(blur));
            }
            #[cfg(windows)]
            start_window_icon_loop(app.handle().clone());
            start_live_usage_loop(app.handle().clone());
            auto_install_cli_command(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                if window.label() == "main" || window.label() == tray_popup::POPUP_LABEL {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
            WindowEvent::Focused(false) if window.label() == tray_popup::POPUP_LABEL => {
                tray_popup::hide_popup(window.app_handle(), true);
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            set_window_blur,
            open_release_url,
            get_app_paths,
            list_profiles,
            create_profile,
            update_profile,
            delete_profile,
            get_settings,
            update_settings,
            detect_claude_path,
            detect_existing_session_info,
            import_existing_account,
            inspect_import_source,
            close_claude_using_folder,
            show_main_window,
            hide_tray_popup,
            resize_tray_popup,
            quit_app,
            launch_profile,
            apply_profile_update,
            stop_profile,
            focus_profile,
            launch_profile_cli,
            update_profile_env,
            get_profile_status,
            switch_to_next_profile,
            sync_profiles_config,
            get_cli_command_status,
            install_cli_command,
            uninstall_cli_command,
            get_default_install,
            launch_default_install,
            stop_default_install,
            list_conversations,
            copy_conversation,
        ])
        .build(tauri::generate_context!())
        .expect("Error while starting Claude Multi-Account Launcher")
        .run(|_app, _event| {
            if let tauri::RunEvent::Exit = _event {
                window_icon::restore_all();
            }
            // macOS: a click on the Dock icon reopens the hidden main window.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                tray::show_main_window(_app);
            }
        });
}
