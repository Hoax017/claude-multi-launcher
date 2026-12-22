use std::collections::HashMap;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::profiles::{AppSettings, Profile, ProfileStatus, ProfileStore};

/// Result returned after launching (or focusing) a Claude profile instance.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LaunchResult {
    pub profile_id: String,
    pub pid: u32,
    pub executable_path: PathBuf,
    pub already_running: bool,
}

/// Errors produced while resolving, launching, focusing, or stopping an instance.
#[derive(Debug, Error)]
pub enum LauncherError {
    #[error("Profile not found: {0}")]
    ProfileNotFound(String),

    #[error("Configured Claude executable not found: {0}")]
    ConfiguredExecutableNotFound(PathBuf),

    #[cfg_attr(
        not(target_os = "macos"),
        error(
            "Could not detect claude.exe automatically. Set its path in Settings."
        )
    )]
    #[cfg_attr(
        target_os = "macos",
        error(
            "Could not detect Claude.app automatically. Set its path in Settings."
        )
    )]
    ExecutableNotFound,

    #[error("Could not prepare the profile's isolated folders: {0}")]
    DirectorySetup(#[source] std::io::Error),

    #[error("Failed to launch '{path}': {source}")]
    SpawnFailed {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("No running instance for profile: {0}")]
    ProcessNotRunning(String),

    #[error("Could not stop process {pid}: {source}")]
    KillFailed {
        pid: u32,
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug)]
struct TrackedProcess {
    pid: u32,
    executable_path: PathBuf,
    child: Option<Child>,
}

impl TrackedProcess {
    fn is_alive(&mut self) -> bool {
        if let Some(ref mut child) = self.child {
            match child.try_wait() {
                Ok(Some(_)) => return false,
                Ok(None) => return true,
                Err(_) => {}
            }
        }
        is_pid_alive(self.pid)
    }

    fn terminate(&mut self) -> Result<(), LauncherError> {
        if let Some(ref mut child) = self.child {
            match child.try_wait() {
                Ok(Some(_)) => return Ok(()),
                Ok(None) => {
                    child.kill().map_err(|source| LauncherError::KillFailed {
                        pid: self.pid,
                        source,
                    })?;
                    let _ = child.wait();
                    return Ok(());
                }
                Err(_) => {}
            }
        }

        if is_pid_alive(self.pid) {
            terminate_pid(self.pid).map_err(|source| LauncherError::KillFailed {
                pid: self.pid,
                source,
            })?;
        }
        Ok(())
    }
}

/// Tracks active Claude instances per profile and manages isolated spawning.
#[derive(Debug, Default)]
pub struct ProcessTracker {
    active: HashMap<String, TrackedProcess>,
    /// Desktop instances found by the last process scan (not started by us).
    scanned: HashMap<String, u32>,
    last_active_profile_id: Option<String>,
    accounts: crate::account::AccountCache,
}

impl ProcessTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn last_active_profile_id(&self) -> Option<&str> {
        self.last_active_profile_id.as_deref()
    }

    /// Prunes exited processes from the active map.
    pub fn refresh_all(&mut self) {
        self.active.retain(|_, proc_entry| proc_entry.is_alive());
    }

    /// Returns the live status (`Running { pid }` or `Stopped`) for a profile.
    pub fn status(&mut self, profile_id: &str) -> ProfileStatus {
        if let Some(entry) = self.active.get_mut(profile_id) {
            if entry.is_alive() {
                return ProfileStatus::Running { pid: entry.pid };
            }
            self.active.remove(profile_id);
        }
        match self.scanned.get(profile_id).copied() {
            Some(pid) if is_pid_alive(pid) => ProfileStatus::Running { pid },
            Some(_) => {
                self.scanned.remove(profile_id);
                ProfileStatus::Stopped
            }
            None => ProfileStatus::Stopped,
        }
    }

    /// Updates the `status` field on a slice of profiles using live process tracking.
    pub fn apply_statuses(&mut self, profiles: &mut [Profile]) {
        self.refresh_all();
        let scan = crate::process_scan::ProcessScan::take();
        self.scanned.clear();
        for profile in profiles {
            let scanned_pid = scan.desktop_pid(&desktop_user_data_dir(profile));
            if let Some(pid) = scanned_pid {
                self.scanned.insert(profile.id.clone(), pid);
            }
            profile.status = match self.active.get(&profile.id) {
                Some(entry) => ProfileStatus::Running { pid: entry.pid },
                None => match scanned_pid {
                    Some(pid) => ProfileStatus::Running { pid },
                    None => ProfileStatus::Stopped,
                },
            };
            profile.cli_running = scan.cli_pid(&profile.id).is_some();
            profile.desktop_version = scanned_pid
                .and_then(|_| scan.desktop_exe(&desktop_user_data_dir(profile)))
                .and_then(|exe| crate::profile_bundle::bundle_version_of_exe(&exe));
            profile.usage = crate::usage::current_usage(&profile.id, &desktop_user_data_dir(profile));
            profile.desktop_account = self.accounts.desktop(&desktop_user_data_dir(profile));
            profile.cli_account = self.accounts.cli(&profile.claude_config_dir);
        }
    }

    /// Resolves the executable path from user settings or OS auto-detection.
    pub fn resolve_executable(settings: &AppSettings) -> Result<PathBuf, LauncherError> {
        if let Some(ref configured) = settings.claude_executable_path {
            #[cfg(target_os = "macos")]
            if let Some(inner) = macos::bundle_executable(configured) {
                return Ok(inner);
            }
            if executable_exists(configured) {
                return Ok(configured.clone());
            }
            return Err(LauncherError::ConfiguredExecutableNotFound(
                configured.clone(),
            ));
        }

        detect_claude_executable().ok_or(LauncherError::ExecutableNotFound)
    }

    /// Launches an isolated Claude instance for `profile_id`, or focuses it if already running.
    pub fn launch_profile(
        &mut self,
        store: &ProfileStore,
        profile_id: &str,
    ) -> Result<LaunchResult, LauncherError> {
        let exe_path = Self::resolve_executable(store.settings())?;
        let profile = store
            .get_profile(profile_id)
            .ok_or_else(|| LauncherError::ProfileNotFound(profile_id.to_string()))?;
        let args = desktop_launch_args(profile);
        #[cfg(target_os = "macos")]
        if let Some(bundle) = macos::app_bundle_of(&exe_path) {
            return self.launch_macos_bundle(store, profile_id, &exe_path, &bundle, &args);
        }
        self.launch_profile_with_command(store, profile_id, &exe_path, &args)
    }

    /// macOS: starts the app bundle with `open -n -a`, so launchd (not the
    /// launcher) becomes its parent and owns its privacy (TCC) prompts. The
    /// `open` process exits at once: the real PID comes from a process scan.
    #[cfg(target_os = "macos")]
    fn launch_macos_bundle(
        &mut self,
        store: &ProfileStore,
        profile_id: &str,
        executable: &Path,
        bundle: &Path,
        args: &[String],
    ) -> Result<LaunchResult, LauncherError> {
        let profile = store
            .get_profile(profile_id)
            .ok_or_else(|| LauncherError::ProfileNotFound(profile_id.to_string()))?;

        if let Some(result) = self.focus_if_running(profile, executable) {
            return Ok(result);
        }

        ensure_profile_dirs(profile).map_err(LauncherError::DirectorySetup)?;

        // Per-profile clone with the profile icon (Dock, app switcher); the
        // original bundle when the volume cannot clone.
        let clone = crate::profile_bundle::prepare(
            store.base_dir(),
            &profile.id,
            &profile.name,
            &profile.badge_color,
            bundle,
        );
        let executable_in_clone = clone.as_ref().and_then(|c| {
            executable.strip_prefix(bundle).ok().map(|rel| c.join(rel))
        });
        let (bundle, executable) = match (clone.as_deref(), executable_in_clone.as_deref()) {
            (Some(c), Some(e)) => (c, e),
            _ => (bundle, executable),
        };

        let mut cmd = Command::new("/usr/bin/open");
        cmd.arg("-n")
            .arg("-a")
            .arg(bundle)
            .arg("--args")
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        strip_inherited_claude_env(&mut cmd);
        let status = cmd.status().map_err(|source| LauncherError::SpawnFailed {
            path: bundle.to_path_buf(),
            source,
        })?;
        if !status.success() {
            return Err(LauncherError::SpawnFailed {
                path: bundle.to_path_buf(),
                source: std::io::Error::other(format!("open exited with status {status}")),
            });
        }

        let user_data_dir = desktop_user_data_dir(profile);
        let mut pid = None;
        for _ in 0..30 {
            pid = crate::process_scan::ProcessScan::take().desktop_pid(&user_data_dir);
            if pid.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if let Some(pid) = pid {
            self.active.insert(
                profile.id.clone(),
                TrackedProcess {
                    pid,
                    executable_path: executable.to_path_buf(),
                    child: None,
                },
            );
        }
        self.last_active_profile_id = Some(profile.id.clone());

        Ok(LaunchResult {
            profile_id: profile.id.clone(),
            pid: pid.unwrap_or(0),
            executable_path: executable.to_path_buf(),
            already_running: false,
        })
    }

    /// Focuses the profile's instance when it already runs.
    fn focus_if_running(&mut self, profile: &Profile, executable: &Path) -> Option<LaunchResult> {
        let ProfileStatus::Running { pid } = self.status(&profile.id) else {
            return None;
        };
        self.last_active_profile_id = Some(profile.id.clone());
        let _ = focus_window_by_pid(pid);
        let existing_exe = self
            .active
            .get(&profile.id)
            .map(|p| p.executable_path.clone())
            .unwrap_or_else(|| executable.to_path_buf());
        Some(LaunchResult {
            profile_id: profile.id.clone(),
            pid,
            executable_path: existing_exe,
            already_running: true,
        })
    }

    /// Internal/testable helper that spawns `executable` with optional extra args and isolated env vars.
    pub fn launch_profile_with_command<S: AsRef<OsStr>>(
        &mut self,
        store: &ProfileStore,
        profile_id: &str,
        executable: &Path,
        args: &[S],
    ) -> Result<LaunchResult, LauncherError> {
        let profile = store
            .get_profile(profile_id)
            .ok_or_else(|| LauncherError::ProfileNotFound(profile_id.to_string()))?;

        if let Some(result) = self.focus_if_running(profile, executable) {
            return Ok(result);
        }

        if !executable_exists(executable) {
            return Err(LauncherError::ConfiguredExecutableNotFound(
                executable.to_path_buf(),
            ));
        }

        ensure_profile_dirs(profile).map_err(LauncherError::DirectorySetup)?;

        let mut cmd = Command::new(executable);
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        strip_inherited_claude_env(&mut cmd);
        apply_isolated_env(&mut cmd, profile);
        if profile.env_apply_to_desktop {
            cmd.envs(&profile.env_vars);
        }

        let child = cmd.spawn().map_err(|source| LauncherError::SpawnFailed {
            path: executable.to_path_buf(),
            source,
        })?;
        let pid = child.id();

        self.active.insert(
            profile.id.clone(),
            TrackedProcess {
                pid,
                executable_path: executable.to_path_buf(),
                child: Some(child),
            },
        );
        self.last_active_profile_id = Some(profile.id.clone());

        Ok(LaunchResult {
            profile_id: profile.id.clone(),
            pid,
            executable_path: executable.to_path_buf(),
            already_running: false,
        })
    }

    /// Brings the running window for `profile_id` to the foreground.
    pub fn focus_profile(&mut self, profile_id: &str) -> Result<bool, LauncherError> {
        match self.status(profile_id) {
            ProfileStatus::Running { pid } => Ok(focus_window_by_pid(pid)),
            ProfileStatus::Stopped => Err(LauncherError::ProcessNotRunning(profile_id.to_string())),
        }
    }

    /// Terminates the tracked Claude instance for `profile_id`.
    pub fn stop_profile(&mut self, profile_id: &str) -> Result<ProfileStatus, LauncherError> {
        if !self.active.contains_key(profile_id) {
            // Instance found by the process scan (started outside this launcher run).
            if let Some(pid) = self.scanned.remove(profile_id) {
                if is_pid_alive(pid) {
                    terminate_pid(pid).map_err(|source| LauncherError::KillFailed { pid, source })?;
                    return Ok(ProfileStatus::Stopped);
                }
            }
        }
        let mut entry = self
            .active
            .remove(profile_id)
            .ok_or_else(|| LauncherError::ProcessNotRunning(profile_id.to_string()))?;

        if !entry.is_alive() {
            return Err(LauncherError::ProcessNotRunning(profile_id.to_string()));
        }

        entry.terminate()?;
        Ok(ProfileStatus::Stopped)
    }
}

/// macOS: builds the profile's Claude.app clone and icon ahead of its first
/// launch (see `profile_bundle`). Returns what to run in a background thread,
/// so the caller does not hold the store lock while cloning. No-op elsewhere.
pub fn profile_bundle_job(store: &ProfileStore, profile: &Profile) -> Option<impl FnOnce() + Send> {
    #[cfg(target_os = "macos")]
    {
        let exe = ProcessTracker::resolve_executable(store.settings()).ok()?;
        let bundle = macos::app_bundle_of(&exe)?;
        let base = store.base_dir().to_path_buf();
        let (id, name, color) = (
            profile.id.clone(),
            profile.name.clone(),
            profile.badge_color.clone(),
        );
        Some(move || {
            crate::profile_bundle::prepare(&base, &id, &name, &color, &bundle);
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (store, profile);
        None::<fn()>
    }
}

fn ensure_profile_dirs(profile: &Profile) -> Result<(), std::io::Error> {
    fs::create_dir_all(&profile.app_data_dir)?;
    fs::create_dir_all(&profile.claude_config_dir)?;
    Ok(())
}

/// True for regular files and for Windows app execution aliases
/// (`WindowsApps\*.exe` reparse points), which `is_file()` cannot follow.
pub fn executable_exists(path: &Path) -> bool {
    path.is_file() || fs::symlink_metadata(path).is_ok_and(|m| !m.is_dir())
}

/// Electron user-data folder of a profile (where imports copy the Desktop session).
pub fn desktop_user_data_dir(profile: &Profile) -> PathBuf {
    profile.app_data_dir.join("Claude")
}

/// Command-line arguments that point Claude Desktop at the profile's own data.
///
/// The data folder is passed explicitly with Chromium's `--user-data-dir`
/// switch on every OS: the Microsoft Store build ignores an overridden
/// `APPDATA`, and on macOS Electron's single-instance lock is tied to the
/// user-data folder, so without it every profile joins the default instance.
fn desktop_launch_args(profile: &Profile) -> Vec<String> {
    vec![format!(
        "--user-data-dir={}",
        desktop_user_data_dir(profile).display()
    )]
}

/// Environment for a Claude Desktop launch.
///
/// Windows: nothing is injected. The Microsoft Store build ignores
/// `--user-data-dir` and joins the default instance when `APPDATA` is
/// overridden, and `CLAUDE_CONFIG_DIR` would make the app's embedded Claude
/// Code reuse the CLI credentials of the profile. Isolation comes from
/// `--user-data-dir` alone (see `desktop_launch_args`).
fn apply_isolated_env(cmd: &mut Command, profile: &Profile) {
    #[cfg(target_os = "windows")]
    {
        let _ = (cmd, profile);
    }
    #[cfg(not(target_os = "windows"))]
    {
        cmd.env("CLAUDE_CONFIG_DIR", &profile.claude_config_dir);
    }
}

/// Detects the official Claude Desktop / Claude Code executable on the current OS.
pub fn detect_claude_executable() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Some(found) = detect_windows_claude_executable() {
            return Some(found);
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Some(found) = os_unix_candidates().into_iter().find(|p| p.is_file()) {
            return Some(found);
        }
    }

    // macOS: `claude` in PATH is the Claude Code CLI, never the Desktop app.
    #[cfg(target_os = "macos")]
    {
        None
    }

    // On Windows, `claude.exe` in PATH is usually the Claude Code CLI, which
    // exits at once without a terminal: only accept the Desktop alias there.
    #[cfg(not(target_os = "macos"))]
    {
        #[cfg(target_os = "windows")]
        let bin_name = "claude-desktop.exe";
        #[cfg(not(target_os = "windows"))]
        let bin_name = "claude";

        find_in_path(bin_name)
    }
}

#[cfg(target_os = "windows")]
fn detect_windows_claude_executable() -> Option<PathBuf> {
    let mut candidates = Vec::new();

    if let Some(local_app_data) = env::var_os("LOCALAPPDATA") {
        let local_dir = PathBuf::from(&local_app_data);
        let anthropic_dir = local_dir.join("AnthropicClaude");
        candidates.push(anthropic_dir.join("claude.exe"));

        // Squirrel layouts may also place claude.exe inside `app-<version>\claude.exe`.
        if let Ok(entries) = fs::read_dir(&anthropic_dir) {
            let mut app_dirs: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|entry| entry.path()))
                .filter(|p| {
                    p.is_dir()
                        && p.file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n.starts_with("app-"))
                })
                .collect();
            app_dirs.sort();
            app_dirs.reverse();
            for dir in app_dirs {
                candidates.push(dir.join("claude.exe"));
            }
        }

        candidates.push(local_dir.join("Programs").join("Claude").join("claude.exe"));
        // Microsoft Store (MSIX) build: app execution alias to WindowsApps\Claude_*\app\Claude.exe.
        candidates.push(
            local_dir
                .join("Microsoft")
                .join("WindowsApps")
                .join("claude-desktop.exe"),
        );
    }

    if let Some(program_files) = env::var_os("ProgramFiles") {
        let pf = PathBuf::from(program_files);
        candidates.push(pf.join("AnthropicClaude").join("claude.exe"));
        candidates.push(pf.join("Claude").join("claude.exe"));
    }

    if let Some(found) = candidates.into_iter().find(|p| executable_exists(p)) {
        return Some(found);
    }

    detect_windows_claude_from_registry()
}

#[cfg(target_os = "windows")]
fn detect_windows_claude_from_registry() -> Option<PathBuf> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
    use winreg::RegKey;

    let hives = [
        RegKey::predef(HKEY_CURRENT_USER),
        RegKey::predef(HKEY_LOCAL_MACHINE),
    ];

    // 1. Check standard App Paths registrations.
    let app_paths_subkeys = [
        r"Software\Microsoft\Windows\CurrentVersion\App Paths\claude.exe",
        r"Software\Microsoft\Windows\CurrentVersion\App Paths\Claude.exe",
    ];
    for hive in &hives {
        for subkey in &app_paths_subkeys {
            if let Ok(key) = hive.open_subkey_with_flags(subkey, KEY_READ) {
                if let Ok(raw) = key.get_value::<String, _>("") {
                    if let Some(path) = parse_executable_candidate(&raw) {
                        if path.is_file() {
                            return Some(path);
                        }
                    }
                }
            }
        }
    }

    // 2. Fallback: scan Uninstall keys for Anthropic / Claude installations.
    let uninstall_subkeys = [
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    for hive in &hives {
        for uninstall_path in &uninstall_subkeys {
            let Ok(uninstall_key) = hive.open_subkey_with_flags(uninstall_path, KEY_READ) else {
                continue;
            };
            for subkey_name in uninstall_key.enum_keys().filter_map(Result::ok) {
                let Ok(app_key) = uninstall_key.open_subkey_with_flags(&subkey_name, KEY_READ)
                else {
                    continue;
                };

                let display_name: String = app_key.get_value("DisplayName").unwrap_or_default();
                let publisher: String = app_key.get_value("Publisher").unwrap_or_default();
                let is_claude = display_name.eq_ignore_ascii_case("Claude")
                    || (display_name.to_ascii_lowercase().contains("claude")
                        && publisher.to_ascii_lowercase().contains("anthropic"))
                    || subkey_name.to_ascii_lowercase().contains("anthropicclaude");

                if !is_claude {
                    continue;
                }

                if let Ok(install_loc) = app_key.get_value::<String, _>("InstallLocation") {
                    let candidate = PathBuf::from(install_loc.trim().trim_matches('"'))
                        .join("claude.exe");
                    if candidate.is_file() {
                        return Some(candidate);
                    }
                }

                if let Ok(display_icon) = app_key.get_value::<String, _>("DisplayIcon") {
                    if let Some(candidate) = parse_executable_candidate(&display_icon) {
                        if candidate.is_file() {
                            return Some(candidate);
                        }
                    }
                }

                if let Ok(uninstall_str) = app_key.get_value::<String, _>("UninstallString") {
                    if let Some(uninstaller) = parse_executable_candidate(&uninstall_str) {
                        if let Some(parent) = uninstaller.parent() {
                            let candidate = parent.join("claude.exe");
                            if candidate.is_file() {
                                return Some(candidate);
                            }
                        }
                    }
                }
            }
        }
    }

    None
}

#[cfg(any(target_os = "windows", test))]
fn parse_executable_candidate(raw: &str) -> Option<PathBuf> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    let extracted = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        // Strip trailing icon index like `,0` or arguments after `.exe `.
        let before_comma = trimmed.split(',').next().unwrap_or(trimmed).trim();
        if let Some(exe_idx) = before_comma.to_ascii_lowercase().find(".exe") {
            &before_comma[..exe_idx + 4]
        } else {
            before_comma
        }
    };

    let cleaned = extracted.trim();
    if cleaned.is_empty() {
        None
    } else {
        Some(PathBuf::from(cleaned))
    }
}

#[cfg(not(target_os = "windows"))]
fn os_unix_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from(
            "/Applications/Claude.app/Contents/MacOS/Claude",
        ));
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join("Applications/Claude.app/Contents/MacOS/Claude"));
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join(".local/bin/claude"));
        }
        candidates.push(PathBuf::from("/usr/local/bin/claude"));
        candidates.push(PathBuf::from("/usr/bin/claude"));
    }

    candidates
}

/// Removes Claude Code session variables inherited from the environment the
/// launcher was started from (e.g. `CLAUDE_CODE_CHILD_SESSION` when started
/// from a Claude Code terminal), so launched instances behave as top-level ones.
fn strip_inherited_claude_env(cmd: &mut Command) {
    for (key, _) in env::vars_os() {
        let upper = key.to_string_lossy().to_ascii_uppercase();
        // Claude Code / Agent SDK session variables (CLAUDE_CODE_*, CLAUDE_PID,
        // CLAUDE_EFFORT...), its local API proxy (ANTHROPIC_BASE_URL) and the
        // agent marker. Per-profile values are re-applied afterwards.
        if upper.starts_with("CLAUDE") || upper.starts_with("ANTHROPIC_") || upper == "AI_AGENT" {
            cmd.env_remove(&key);
        }
    }
}

/// Opens a new terminal window running the Claude Code CLI for `profile`,
/// with `CLAUDE_CONFIG_DIR` pointing at the profile's own config folder.
pub fn launch_cli(profile: &Profile, cwd: Option<&Path>) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let cli_found = find_in_path("claude.exe").is_some();
    // An app started from the Finder only has a minimal PATH: ask the login shell.
    #[cfg(target_os = "macos")]
    let cli_found = macos::cli_available();
    #[cfg(all(unix, not(target_os = "macos")))]
    let cli_found = find_in_path("claude").is_some();

    if !cli_found {
        return Err(
            "Claude Code (CLI) not found in PATH. Install Claude Code and try again."
                .into(),
        );
    }
    fs::create_dir_all(&profile.claude_config_dir)
        .map_err(|e| format!("Could not create the config folder: {e}"))?;
    let home = match cwd {
        Some(dir) if dir.is_dir() => dir.to_path_buf(),
        Some(dir) => return Err(format!("Folder not found: {}", dir.display())),
        None => dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")),
    };

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        // `start` gives the terminal its own console (a GUI parent has no
        // stdin, so a directly spawned cmd would read EOF and close at once).
        // The title doubles as a marker so the process scan can find it.
        let marker = crate::process_scan::cli_marker(&profile.id);
        let mut cmd = Command::new("cmd");
        apply_cli_env(&mut cmd, profile);
        cmd
            .raw_arg(format!(
                "/d /c start \"{marker}\" cmd /d /k \"title {marker} && claude\""
            ))
            .current_dir(&home)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Could not open the terminal: {e}"))?;
    }

    #[cfg(target_os = "macos")]
    {
        // Terminal runs the user's login shell, so PATH is the usual one. The
        // `CML_PROFILE_ID` variable marks the CLI process for the process scan.
        let extra_env: String = profile
            .env_vars
            .iter()
            .map(|(k, v)| format!("{}={} ", k, macos::sh_quote(v)))
            .collect();
        let shell_cmd = format!(
            "cd {} && {}{}={} CLAUDE_CONFIG_DIR={} claude",
            macos::sh_quote(&home.to_string_lossy()),
            extra_env,
            crate::process_scan::CLI_PROFILE_ENV,
            macos::sh_quote(&profile.id),
            macos::sh_quote(&profile.claude_config_dir.to_string_lossy()),
        );
        let script = format!(
            "tell application \"Terminal\" to do script {}",
            macos::applescript_string(&shell_cmd)
        );
        Command::new("osascript")
            .args(["-e", &script, "-e", "tell application \"Terminal\" to activate"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Could not open Terminal: {e}"))?;
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let mut cmd = Command::new("x-terminal-emulator");
        apply_cli_env(&mut cmd, profile);
        cmd.args(["-e", "claude"])
            .current_dir(&home)
            .spawn()
            .map_err(|e| format!("Could not open a terminal: {e}"))?;
    }

    Ok(())
}

/// Environment of a Claude Code (CLI) launch for `profile`: inherited Claude
/// session variables removed, then the profile's extra variables, its
/// `CLAUDE_CONFIG_DIR`, and the `CML_PROFILE_ID` marker the process scan
/// uses outside Windows.
pub fn apply_cli_env(cmd: &mut Command, profile: &Profile) {
    strip_inherited_claude_env(cmd);
    cmd.envs(&profile.env_vars)
        .env("CLAUDE_CONFIG_DIR", &profile.claude_config_dir)
        .env(crate::process_scan::CLI_PROFILE_ENV, &profile.id);
}

/// Finds the Claude Code CLI from a terminal: the PATH first (`claude.exe`,
/// then the npm shim `claude.cmd` on Windows), then the usual install
/// folders outside Windows.
pub fn find_claude_cli() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        find_in_path("claude.exe").or_else(|| find_in_path("claude.cmd"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(found) = find_in_path("claude") {
            return Some(found);
        }
        let mut known = vec![
            PathBuf::from("/opt/homebrew/bin/claude"),
            PathBuf::from("/usr/local/bin/claude"),
        ];
        if let Some(home) = dirs::home_dir() {
            known.insert(0, home.join(".local/bin/claude"));
            known.push(home.join(".claude/local/claude"));
        }
        known.into_iter().find(|p| p.is_file())
    }
}

/// Runs the Claude Code CLI for `profile` in the current terminal, in `cwd`,
/// with `args` passed through. The CLI takes over the terminal: stdio is
/// inherited and its exit code is returned (Unix replaces the current
/// process, so this only returns on error there).
pub fn run_cli_in_terminal(
    profile: &Profile,
    cwd: &Path,
    args: &[std::ffi::OsString],
) -> Result<i32, String> {
    let claude = find_claude_cli().ok_or_else(|| {
        "Claude Code (CLI) not found in PATH. Install Claude Code and try again.".to_string()
    })?;
    fs::create_dir_all(&profile.claude_config_dir)
        .map_err(|e| format!("Could not create the config folder: {e}"))?;
    if !cwd.is_dir() {
        return Err(format!("Folder not found: {}", cwd.display()));
    }
    let mut cmd = Command::new(&claude);
    apply_cli_env(&mut cmd, profile);
    cmd.args(args).current_dir(cwd);
    hand_over_terminal(cmd, &claude)
}

/// Unix: the current process becomes claude (same pid, stdio, signals and
/// exit code). Only returns when the exec failed.
#[cfg(unix)]
fn hand_over_terminal(mut cmd: Command, claude: &Path) -> Result<i32, String> {
    use std::os::unix::process::CommandExt;
    let err = cmd.exec();
    Err(format!("Failed to launch '{}': {err}", claude.display()))
}

/// Windows: runs claude with the inherited console and waits for its exit code.
#[cfg(windows)]
fn hand_over_terminal(mut cmd: Command, claude: &Path) -> Result<i32, String> {
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;

    // Ctrl+C reaches every process of the console: this one must stay
    // alive until claude exits. A handler routine (unlike the "ignore"
    // flag) is not inherited, so claude still gets Ctrl+C.
    unsafe extern "system" fn keep_alive(_ctrl_type: u32) -> i32 {
        1
    }
    unsafe {
        SetConsoleCtrlHandler(Some(keep_alive), 1);
    }
    let status = cmd
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("Failed to launch '{}': {e}", claude.display()))?;
    Ok(status.code().unwrap_or(1))
}

fn find_in_path(binary_name: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    env::split_paths(&path_var)
        .map(|dir| dir.join(binary_name))
        .find(|candidate| executable_exists(candidate))
}

#[cfg(target_os = "windows")]
pub(crate) fn is_pid_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let mut exit_code: u32 = 0;
        let ok = GetExitCodeProcess(handle, &mut exit_code);
        CloseHandle(handle);
        ok != 0 && exit_code == STILL_ACTIVE as u32
    }
}

#[cfg(unix)]
pub(crate) fn is_pid_alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    if pid <= 0 {
        return false;
    }
    // Signal 0 only checks existence; EPERM means it exists under another user.
    let rc = unsafe { libc::kill(pid, 0) };
    rc == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

#[cfg(target_os = "windows")]
fn terminate_pid(pid: u32) -> Result<(), std::io::Error> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if handle.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let ok = TerminateProcess(handle, 1);
        let err = if ok == 0 {
            Some(std::io::Error::last_os_error())
        } else {
            None
        };
        CloseHandle(handle);
        match err {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn terminate_pid(pid: u32) -> Result<(), std::io::Error> {
    let status = Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!(
            "kill exited with status {status}"
        )))
    }
}

#[cfg(target_os = "windows")]
fn focus_window_by_pid(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetForegroundWindow,
        ShowWindow, SW_RESTORE,
    };

    struct SearchCtx {
        target_pid: u32,
        found_hwnd: HWND,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> i32 {
        let ctx = &mut *(lparam as *mut SearchCtx);
        let mut window_pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut window_pid);

        if window_pid == ctx.target_pid && IsWindowVisible(hwnd) != 0 {
            ctx.found_hwnd = hwnd;
            return 0; // stop enumerating
        }
        1
    }

    unsafe {
        let mut ctx = SearchCtx {
            target_pid: pid,
            found_hwnd: std::ptr::null_mut(),
        };
        EnumWindows(Some(enum_cb), (&mut ctx as *mut SearchCtx) as LPARAM);

        if ctx.found_hwnd.is_null() {
            return false;
        }
        if IsIconic(ctx.found_hwnd) != 0 {
            ShowWindow(ctx.found_hwnd, SW_RESTORE);
        }
        SetForegroundWindow(ctx.found_hwnd) != 0
    }
}

#[cfg(target_os = "macos")]
fn focus_window_by_pid(pid: u32) -> bool {
    use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication};
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid) else {
        return false;
    };
    app.activateWithOptions(NSApplicationActivationOptions::ActivateAllWindows)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn focus_window_by_pid(_pid: u32) -> bool {
    false
}

#[cfg(any(target_os = "macos", test))]
mod macos {
    use std::path::{Path, PathBuf};

    fn is_app_bundle(path: &Path) -> bool {
        path.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")) && path.is_dir()
    }

    /// The `.app` bundle containing `path` (or `path` itself when it is one).
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn app_bundle_of(path: &Path) -> Option<PathBuf> {
        path.ancestors().find(|p| is_app_bundle(p)).map(Path::to_path_buf)
    }

    /// Main executable of a `.app` bundle chosen as the Claude path.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn bundle_executable(path: &Path) -> Option<PathBuf> {
        if !is_app_bundle(path) {
            return None;
        }
        let macos_dir = path.join("Contents").join("MacOS");
        let named = macos_dir.join("Claude");
        if named.is_file() {
            return Some(named);
        }
        let by_stem = macos_dir.join(path.file_stem()?);
        if by_stem.is_file() {
            return Some(by_stem);
        }
        let mut files: Vec<PathBuf> = std::fs::read_dir(&macos_dir)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .collect();
        files.sort();
        files.into_iter().next()
    }

    /// True when the Claude Code CLI is in one of its usual install folders
    /// or reachable from the user's login shell (an app started from the
    /// Finder only gets a minimal PATH).
    #[cfg(target_os = "macos")]
    pub fn cli_available() -> bool {
        use std::process::{Command, Stdio};

        let mut known: Vec<PathBuf> = vec![
            PathBuf::from("/opt/homebrew/bin/claude"),
            PathBuf::from("/usr/local/bin/claude"),
        ];
        if let Some(home) = dirs::home_dir() {
            known.push(home.join(".local/bin/claude"));
            known.push(home.join(".claude/local/claude"));
        }
        if known.iter().any(|p| p.exists()) {
            return true;
        }
        let shell = std::env::var("SHELL")
            .ok()
            .filter(|s| s.starts_with('/'))
            .unwrap_or_else(|| "/bin/zsh".into());
        Command::new(shell)
            .args(["-lc", "command -v claude"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    /// Single-quotes `s` for a POSIX shell.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn sh_quote(s: &str) -> String {
        format!("'{}'", s.replace('\'', r"'\''"))
    }

    /// Double-quoted AppleScript string literal.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn applescript_string(s: &str) -> String {
        format!("\"{}\"", s.replace('\\', r"\\").replace('"', "\\\""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::CreateProfileInput;
    use std::thread;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    fn temp_base_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        env::temp_dir().join(format!("claude-launcher-test-{label}-{nanos}"))
    }

    #[test]
    fn parses_windows_registry_executable_candidates() {
        assert_eq!(
            parse_executable_candidate(
                "\"C:\\Users\\Test\\AppData\\Local\\AnthropicClaude\\claude.exe\",0"
            ),
            Some(PathBuf::from(
                "C:\\Users\\Test\\AppData\\Local\\AnthropicClaude\\claude.exe"
            ))
        );
        assert_eq!(
            parse_executable_candidate(
                "C:\\Program Files\\AnthropicClaude\\claude.exe --squirrel-uninstall"
            ),
            Some(PathBuf::from(
                "C:\\Program Files\\AnthropicClaude\\claude.exe"
            ))
        );
        assert_eq!(parse_executable_candidate("   "), None);
    }

    #[test]
    fn macos_quoting_survives_quotes_and_backslashes() {
        assert_eq!(macos::sh_quote("/Users/O'Neil/x y"), r"'/Users/O'\''Neil/x y'");
        assert_eq!(
            macos::applescript_string(r#"cd 'a "b" \c'"#),
            r#""cd 'a \"b\" \\c'""#
        );
    }

    #[test]
    fn macos_bundle_paths_resolve_to_inner_executable() {
        let base = temp_base_dir("bundle");
        let bundle = base.join("Claude.app");
        let exe = bundle.join("Contents").join("MacOS").join("Claude");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, b"").unwrap();
        assert_eq!(macos::bundle_executable(&bundle), Some(exe.clone()));
        assert_eq!(macos::app_bundle_of(&exe), Some(bundle.clone()));
        assert_eq!(macos::bundle_executable(&exe), None);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn desktop_args_always_point_at_profile_user_data() {
        let base_dir = temp_base_dir("args");
        let mut store = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();
        let profile = store
            .create_profile(CreateProfileInput {
                name: "Args".into(),
                badge_color: None,
            })
            .unwrap();
        assert_eq!(
            desktop_launch_args(&profile),
            vec![format!("--user-data-dir={}", desktop_user_data_dir(&profile).display())]
        );
        let _ = fs::remove_dir_all(&base_dir);
    }

    #[test]
    fn resolve_executable_errors_when_configured_path_missing() {
        let settings = AppSettings {
            claude_executable_path: Some(PathBuf::from("C:\\nonexistent\\claude.exe")),
            ..AppSettings::default()
        };
        let err = ProcessTracker::resolve_executable(&settings).unwrap_err();
        assert!(matches!(
            err,
            LauncherError::ConfiguredExecutableNotFound(_)
        ));
    }

    #[test]
    fn launch_injects_isolated_env_and_creates_dirs() {
        let base_dir = temp_base_dir("env-isolation");
        let mut store = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();
        let profile = store
            .create_profile(CreateProfileInput {
                name: "Pro Test".into(),
                badge_color: None,
            })
            .unwrap();

        // Delete dirs first to verify launch recreates them automatically if missing.
        fs::remove_dir_all(&profile.app_data_dir).unwrap();
        fs::remove_dir_all(&profile.claude_config_dir).unwrap();

        let output_file = base_dir.join("env-capture.txt");
        let mut tracker = ProcessTracker::new();

        #[cfg(target_os = "windows")]
        let (shell_exe, shell_args): (PathBuf, Vec<String>) = {
            let system_root = env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
            let ps_exe = PathBuf::from(system_root)
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe");
            let script = format!(
                "[System.IO.File]::WriteAllText('{}', ($env:APPDATA + '|' + $env:CLAUDE_CONFIG_DIR))",
                output_file.display().to_string().replace('\'', "''")
            );
            (
                ps_exe,
                vec!["-NoProfile".into(), "-Command".into(), script],
            )
        };

        #[cfg(not(target_os = "windows"))]
        let (shell_exe, shell_args): (PathBuf, Vec<String>) = (
            PathBuf::from("/bin/sh"),
            vec![
                "-c".into(),
                format!("printf '%s' \"$CLAUDE_CONFIG_DIR\" > \"{}\"", output_file.display()),
            ],
        );

        let result = tracker
            .launch_profile_with_command(&store, &profile.id, &shell_exe, &shell_args)
            .unwrap();
        assert!(!result.already_running);
        assert!(result.pid > 0);
        assert!(profile.app_data_dir.is_dir());
        assert!(profile.claude_config_dir.is_dir());

        // Wait for the short-lived child process to finish writing the file.
        for _ in 0..100 {
            if tracker.status(&profile.id) == ProfileStatus::Stopped && output_file.exists() {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let captured = fs::read_to_string(&output_file).unwrap();
        let trimmed = captured.trim();

        #[cfg(target_os = "windows")]
        {
            // No env override on Windows: APPDATA and CLAUDE_CONFIG_DIR are inherited.
            let (app_data, config_dir) = trimmed.split_once('|').unwrap();
            assert_ne!(app_data, profile.app_data_dir.to_string_lossy());
            assert_ne!(config_dir, profile.claude_config_dir.to_string_lossy());
        }
        #[cfg(not(target_os = "windows"))]
        {
            assert_eq!(trimmed, profile.claude_config_dir.to_string_lossy());
        }

        let _ = fs::remove_dir_all(&base_dir);
    }

    #[test]
    fn tracks_running_pid_prevents_duplicate_spawn_and_stops_cleanly() {
        let base_dir = temp_base_dir("pid-tracking");
        let mut store = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();
        let profile = store
            .create_profile(CreateProfileInput {
                name: "Active Session".into(),
                badge_color: None,
            })
            .unwrap();

        let mut tracker = ProcessTracker::new();
        assert_eq!(tracker.status(&profile.id), ProfileStatus::Stopped);

        #[cfg(target_os = "windows")]
        let (exe, args): (PathBuf, Vec<String>) = {
            let system_root = env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
            (
                PathBuf::from(system_root)
                    .join("System32")
                    .join("PING.EXE"),
                vec![
                    "-n".into(),
                    "10".into(),
                    "127.0.0.1".into(),
                ],
            )
        };

        #[cfg(not(target_os = "windows"))]
        let (exe, args): (PathBuf, Vec<String>) =
            (PathBuf::from("/bin/sleep"), vec!["10".into()]);

        let first = tracker
            .launch_profile_with_command(&store, &profile.id, &exe, &args)
            .unwrap();
        assert!(!first.already_running);
        assert_eq!(
            tracker.status(&profile.id),
            ProfileStatus::Running { pid: first.pid }
        );

        // Launching the same profile again returns `already_running: true` with the same PID.
        let second = tracker
            .launch_profile_with_command(&store, &profile.id, &exe, &args)
            .unwrap();
        assert!(second.already_running);
        assert_eq!(second.pid, first.pid);

        // Stop kills the process and marks the profile stopped.
        let status_after_stop = tracker.stop_profile(&profile.id).unwrap();
        assert_eq!(status_after_stop, ProfileStatus::Stopped);
        assert_eq!(tracker.status(&profile.id), ProfileStatus::Stopped);

        let _ = fs::remove_dir_all(&base_dir);
    }
}
