use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

const CONFIG_FILE_NAME: &str = "profiles.json";
const PROFILES_DIR_NAME: &str = "profiles";
const APP_DIR_NAME: &str = "ClaudeLauncher";
const SCHEMA_VERSION: u32 = 1;

/// Badge colors offered by default (same presets as the app's color picker).
pub const DEFAULT_BADGE_COLORS: &[&str] = &[
    "#D97757", // Terracotta
    "#2563EB", // Bleu
    "#059669", // Émeraude
    "#7C3AED", // Violet
    "#D97706", // Ambre
    "#18181B", // Ardoise
];

/// Runtime status of a Claude profile instance.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum ProfileStatus {
    #[default]
    Stopped,
    Running {
        pid: u32,
    },
}

/// Public profile representation shared between backend and frontend.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub badge_color: String,
    pub app_data_dir: PathBuf,
    pub claude_config_dir: PathBuf,
    pub status: ProfileStatus,
    /// True while a Claude Code CLI terminal opened for this profile is running.
    #[serde(default)]
    pub cli_running: bool,
    /// Version of the Claude Desktop bundle the running instance was started
    /// from (macOS), `None` when stopped or unknown.
    #[serde(default)]
    pub desktop_version: Option<String>,
    /// Newer Claude version already downloaded for this profile's app copy,
    /// waiting for its installer (macOS), `None` otherwise.
    #[serde(default)]
    pub pending_update: Option<String>,
    /// Latest plan usage recorded by Claude Desktop for this profile.
    #[serde(default)]
    pub usage: Option<crate::usage::PlanUsage>,
    /// Account signed in to Claude Desktop, read from its local cache.
    #[serde(default)]
    pub desktop_account: Option<crate::account::AccountInfo>,
    /// Account the Claude Code CLI is logged in with.
    #[serde(default)]
    pub cli_account: Option<crate::account::AccountInfo>,
    /// Folders the CLI was recently opened in, most recent first.
    #[serde(default)]
    pub cli_recent_dirs: Vec<PathBuf>,
    /// Extra environment variables for this profile's Claude Code launches.
    #[serde(default)]
    pub env_vars: BTreeMap<String, String>,
    /// Also pass `env_vars` to the Claude Desktop app (its embedded Claude Code).
    #[serde(default)]
    pub env_apply_to_desktop: bool,
}

/// Selective config-sharing flags between profiles (Step 5).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SyncSettings {
    pub sync_claude_md: bool,
    pub sync_mcp_servers: bool,
    pub sync_skills_and_commands: bool,
}

/// General launcher settings persisted in `profiles.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub claude_executable_path: Option<PathBuf>,
    pub launch_at_startup: bool,
    pub master_profile_id: Option<String>,
    #[serde(default)]
    pub sync_options: SyncSettings,
    /// UI language code (see `crate::i18n::SUPPORTED_LANGUAGES`).
    #[serde(default = "default_language")]
    pub language: String,
    /// Backdrop blur behind the main window, in points (applied on macOS).
    #[serde(default = "default_window_blur")]
    pub window_blur: u8,
    /// Opacity of the main window background, in percent.
    #[serde(default = "default_window_opacity")]
    pub window_opacity: u8,
    /// Check GitHub releases for a newer version at startup and every 24 h.
    #[serde(default = "default_true")]
    pub check_updates: bool,
    /// Opt-in: refresh plan usage from Anthropic's API with each profile's
    /// CLI token (see `crate::usage`). Off by default.
    #[serde(default)]
    pub live_usage: bool,
    /// Color theme of the `claude-launcher` terminal menu (see
    /// `crate::cli::theme`); unset or unknown means the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cli_theme: Option<String>,
    /// Usage bar style of the terminal menu (see `crate::cli::bars`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cli_bars: Option<String>,
    /// The user removed the `claude-launcher` terminal command (Settings or
    /// `claude-launcher path uninstall`): the app no longer adds it back at
    /// launch (see `crate::cli_path::auto_install`).
    #[serde(default)]
    pub cli_command_opt_out: bool,
}

fn default_language() -> String {
    crate::i18n::DEFAULT_LANGUAGE.to_string()
}

pub const DEFAULT_WINDOW_BLUR: u8 = 30;
/// Windows has no blur behind the window, so its background is denser.
#[cfg(windows)]
pub const DEFAULT_WINDOW_OPACITY: u8 = 90;
#[cfg(not(windows))]
pub const DEFAULT_WINDOW_OPACITY: u8 = 52;

fn default_window_blur() -> u8 {
    DEFAULT_WINDOW_BLUR
}

fn default_window_opacity() -> u8 {
    DEFAULT_WINDOW_OPACITY
}

fn default_true() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            claude_executable_path: None,
            launch_at_startup: false,
            master_profile_id: None,
            sync_options: SyncSettings::default(),
            language: default_language(),
            window_blur: DEFAULT_WINDOW_BLUR,
            window_opacity: DEFAULT_WINDOW_OPACITY,
            check_updates: true,
            live_usage: false,
            cli_theme: None,
            cli_bars: None,
            cli_command_opt_out: false,
        }
    }
}

/// Resolved OS paths and detected Claude binary path.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppPaths {
    pub base_dir: PathBuf,
    pub config_file: PathBuf,
    pub profiles_dir: PathBuf,
    pub detected_claude_executable: Option<PathBuf>,
}

/// Detected existing Claude Desktop / Claude Code session directories on the host.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExistingSessionInfo {
    pub app_data_claude_dir: Option<PathBuf>,
    pub claude_code_dir: Option<PathBuf>,
}

/// Summary returned after importing an existing Claude session into a new profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub profile: Profile,
    pub imported_app_data: bool,
    pub imported_claude_config: bool,
    pub copied_files: usize,
}

/// Optional user-chosen source folders for an import (overrides auto-detection when set).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSources {
    pub app_data_claude_dir: Option<PathBuf>,
    pub claude_code_dir: Option<PathBuf>,
}

/// Input payload for creating a profile.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProfileInput {
    pub name: String,
    pub badge_color: Option<String>,
}

/// Input payload for updating an existing profile.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfileInput {
    pub id: String,
    pub name: Option<String>,
    pub badge_color: Option<String>,
}

/// Errors produced by profile & configuration operations.
#[derive(Debug, Error)]
pub enum ProfileError {
    #[error("Profile name cannot be empty.")]
    EmptyName,

    #[error("Invalid badge color '{0}' (expected format: #RRGGBB).")]
    InvalidBadgeColor(String),

    #[error("Profile not found: {0}")]
    ProfileNotFound(String),

    #[error("Master profile '{0}' does not exist.")]
    MasterProfileNotFound(String),

    #[error("Invalid or reserved environment variable name: '{0}'")]
    InvalidEnvVar(String),

    #[error("No existing Claude session found (%APPDATA%\\Claude or ~/.claude).")]
    NoExistingSessionFound,

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("File {0} is locked by another program. Close Claude (the one using this folder), then retry the import.")]
    SourceLocked(String),

    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedProfile {
    id: String,
    name: String,
    badge_color: String,
    app_data_dir: PathBuf,
    claude_config_dir: PathBuf,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cli_recent_dirs: Vec<PathBuf>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    env_vars: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    env_apply_to_desktop: bool,
}

impl From<&Profile> for PersistedProfile {
    fn from(profile: &Profile) -> Self {
        Self {
            id: profile.id.clone(),
            name: profile.name.clone(),
            badge_color: profile.badge_color.clone(),
            app_data_dir: profile.app_data_dir.clone(),
            claude_config_dir: profile.claude_config_dir.clone(),
            cli_recent_dirs: profile.cli_recent_dirs.clone(),
            env_vars: profile.env_vars.clone(),
            env_apply_to_desktop: profile.env_apply_to_desktop,
        }
    }
}

impl From<PersistedProfile> for Profile {
    fn from(p: PersistedProfile) -> Self {
        Self {
            id: p.id,
            name: p.name,
            badge_color: p.badge_color,
            app_data_dir: p.app_data_dir,
            claude_config_dir: p.claude_config_dir,
            status: ProfileStatus::Stopped,
            cli_running: false,
            desktop_version: None,
            pending_update: None,
            usage: None,
            desktop_account: None,
            cli_account: None,
            cli_recent_dirs: p.cli_recent_dirs,
            env_vars: p.env_vars,
            env_apply_to_desktop: p.env_apply_to_desktop,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedStore {
    #[serde(default = "default_schema_version")]
    version: u32,
    #[serde(default)]
    settings: AppSettings,
    #[serde(default)]
    profiles: Vec<PersistedProfile>,
}

impl Default for PersistedStore {
    fn default() -> Self {
        Self {
            version: SCHEMA_VERSION,
            settings: AppSettings::default(),
            profiles: Vec::new(),
        }
    }
}

fn default_schema_version() -> u32 {
    SCHEMA_VERSION
}

/// Manages profiles, isolated directories, and `profiles.json` persistence.
#[derive(Debug)]
pub struct ProfileStore {
    base_dir: PathBuf,
    config_file: PathBuf,
    profiles_dir: PathBuf,
    settings: AppSettings,
    profiles: Vec<Profile>,
    /// Modification time and size of `profiles.json` when last read or
    /// written, to notice changes made by another process (the
    /// `claude-launcher` terminal command, see `reload_if_changed`).
    file_stamp: Option<FileStamp>,
}

type FileStamp = (std::time::SystemTime, u64);

fn file_stamp(path: &Path) -> Option<FileStamp> {
    let meta = fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

impl ProfileStore {
    /// Loads `profiles.json` from the OS default launcher directory, or initializes an empty store.
    pub fn load_default() -> Result<Self, ProfileError> {
        Self::load_from_base_dir(resolve_base_dir())
    }

    /// Loads `profiles.json` from a custom base directory (useful for tests and portable setups).
    pub fn load_from_base_dir(base_dir: PathBuf) -> Result<Self, ProfileError> {
        let config_file = base_dir.join(CONFIG_FILE_NAME);
        let profiles_dir = base_dir.join(PROFILES_DIR_NAME);
        let file_stamp = file_stamp(&config_file);

        let persisted = if config_file.exists() {
            let content = fs::read_to_string(&config_file)?;
            if content.trim().is_empty() {
                PersistedStore::default()
            } else {
                serde_json::from_str::<PersistedStore>(&content)?
            }
        } else {
            PersistedStore::default()
        };

        let profiles = persisted.profiles.into_iter().map(Profile::from).collect();

        Ok(Self {
            base_dir,
            config_file,
            profiles_dir,
            settings: persisted.settings,
            profiles,
            file_stamp,
        })
    }

    /// Reloads `profiles.json` when another process changed it since it was
    /// last read or written here (for example a profile created with the
    /// `claude-launcher` terminal command while the app is open). Returns
    /// true when the profiles or settings were reloaded. A file that cannot
    /// be read or parsed is ignored: the in-memory state is kept.
    pub fn reload_if_changed(&mut self) -> bool {
        let current = file_stamp(&self.config_file);
        if current.is_none() || current == self.file_stamp {
            return false;
        }
        match Self::load_from_base_dir(self.base_dir.clone()) {
            Ok(fresh) => {
                *self = fresh;
                true
            }
            Err(_) => false,
        }
    }

    /// Returns resolved launcher directories and auto-detected Claude executable path.
    pub fn app_paths(&self) -> AppPaths {
        AppPaths {
            base_dir: self.base_dir.clone(),
            config_file: self.config_file.clone(),
            profiles_dir: self.profiles_dir.clone(),
            detected_claude_executable: crate::launcher::detect_claude_executable(),
        }
    }

    /// Launcher base folder (holds `profiles.json` and the profile folders).
    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    /// Returns all configured profiles.
    pub fn list_profiles(&self) -> &[Profile] {
        &self.profiles
    }

    /// Looks up a profile by its slug ID.
    pub fn get_profile(&self, id: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    /// Creates a new profile, provisions its isolated directories, and persists `profiles.json`.
    pub fn create_profile(&mut self, input: CreateProfileInput) -> Result<Profile, ProfileError> {
        let name = validate_name(&input.name)?;
        let badge_color = match input.badge_color {
            Some(ref raw) if !raw.trim().is_empty() => validate_hex_color(raw)?,
            _ => pick_default_color(self.profiles.len()),
        };

        let existing_ids: HashSet<&str> = self.profiles.iter().map(|p| p.id.as_str()).collect();
        let id = unique_slug(&name, &existing_ids);

        let profile_root = self.profiles_dir.join(&id);
        let profile = Profile {
            id,
            name,
            badge_color,
            app_data_dir: profile_root.join("appdata"),
            claude_config_dir: profile_root.join("claude-config"),
            status: ProfileStatus::Stopped,
            cli_running: false,
            desktop_version: None,
            pending_update: None,
            usage: None,
            desktop_account: None,
            cli_account: None,
            cli_recent_dirs: Vec::new(),
            env_vars: BTreeMap::new(),
            env_apply_to_desktop: false,
        };

        ensure_profile_dirs(&profile)?;

        self.profiles.push(profile.clone());
        if let Err(err) = self.save() {
            self.profiles.pop();
            return Err(err);
        }

        Ok(profile)
    }

    /// Updates a profile's display name and/or badge color, persisting changes to disk.
    /// Remembers `dir` as the most recent CLI folder of a profile (max 6 entries).
    pub fn record_cli_dir(&mut self, id: &str, dir: &Path) -> Result<Profile, ProfileError> {
        const MAX_RECENT: usize = 6;
        let idx = self
            .profiles
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| ProfileError::ProfileNotFound(id.to_string()))?;
        let key = |p: &Path| p.to_string_lossy().trim_end_matches(['\\', '/']).to_lowercase();
        let new_key = key(dir);
        let prev = self.profiles[idx].clone();
        let recents = &mut self.profiles[idx].cli_recent_dirs;
        recents.retain(|d| key(d) != new_key);
        recents.insert(0, dir.to_path_buf());
        recents.truncate(MAX_RECENT);
        if let Err(err) = self.save() {
            self.profiles[idx] = prev;
            return Err(err);
        }
        Ok(self.profiles[idx].clone())
    }

    /// Replaces the extra environment variables of a profile.
    pub fn set_profile_env(
        &mut self,
        id: &str,
        vars: BTreeMap<String, String>,
        apply_to_desktop: bool,
    ) -> Result<Profile, ProfileError> {
        let idx = self
            .profiles
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| ProfileError::ProfileNotFound(id.to_string()))?;
        let clean = validate_env_vars(vars)?;
        let prev = self.profiles[idx].clone();
        self.profiles[idx].env_vars = clean;
        self.profiles[idx].env_apply_to_desktop = apply_to_desktop;
        if let Err(err) = self.save() {
            self.profiles[idx] = prev;
            return Err(err);
        }
        Ok(self.profiles[idx].clone())
    }

    pub fn update_profile(&mut self, input: UpdateProfileInput) -> Result<Profile, ProfileError> {
        let idx = self
            .profiles
            .iter()
            .position(|p| p.id == input.id)
            .ok_or_else(|| ProfileError::ProfileNotFound(input.id.clone()))?;

        let new_name = match input.name {
            Some(ref raw) => Some(validate_name(raw)?),
            None => None,
        };
        let new_color = match input.badge_color {
            Some(ref raw) => Some(validate_hex_color(raw)?),
            None => None,
        };

        let prev = self.profiles[idx].clone();
        if let Some(name) = new_name {
            self.profiles[idx].name = name;
        }
        if let Some(color) = new_color {
            self.profiles[idx].badge_color = color;
        }

        if let Err(err) = self.save() {
            self.profiles[idx] = prev;
            return Err(err);
        }

        Ok(self.profiles[idx].clone())
    }

    /// Deletes a profile from `profiles.json` and optionally removes its isolated folder on disk.
    pub fn delete_profile(&mut self, id: &str, delete_files: bool) -> Result<(), ProfileError> {
        let idx = self
            .profiles
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| ProfileError::ProfileNotFound(id.to_string()))?;

        let removed = self.profiles.remove(idx);
        let prev_master = self.settings.master_profile_id.clone();
        if self.settings.master_profile_id.as_deref() == Some(id) {
            self.settings.master_profile_id = None;
        }

        if let Err(err) = self.save() {
            self.profiles.insert(idx, removed);
            self.settings.master_profile_id = prev_master;
            return Err(err);
        }

        if delete_files {
            let profile_root = self.profiles_dir.join(&removed.id);
            if profile_root.exists() && is_direct_child(&self.profiles_dir, &profile_root) {
                fs::remove_dir_all(&profile_root)?;
            }
        }

        Ok(())
    }

    /// Ensures the isolated directories (`app_data_dir` and `claude_config_dir`) exist for a profile.
    pub fn ensure_dirs_for_profile(&self, id: &str) -> Result<(), ProfileError> {
        let profile = self
            .get_profile(id)
            .ok_or_else(|| ProfileError::ProfileNotFound(id.to_string()))?;
        ensure_profile_dirs(profile)?;
        Ok(())
    }

    /// Returns general launcher settings.
    pub fn settings(&self) -> &AppSettings {
        &self.settings
    }

    /// Records whether the user removed the terminal command, so the app does
    /// not add it back at launch.
    pub fn set_cli_command_opt_out(&mut self, opt_out: bool) -> Result<(), ProfileError> {
        if self.settings.cli_command_opt_out == opt_out {
            return Ok(());
        }
        self.settings.cli_command_opt_out = opt_out;
        self.save()
    }

    /// Validates and persists updated launcher settings.
    pub fn update_settings(&mut self, mut next: AppSettings) -> Result<AppSettings, ProfileError> {
        if let Some(ref master_id) = next.master_profile_id {
            if !self.profiles.iter().any(|p| &p.id == master_id) {
                return Err(ProfileError::MasterProfileNotFound(master_id.clone()));
            }
        }

        if let Some(ref path) = next.claude_executable_path {
            if path.as_os_str().is_empty() {
                next.claude_executable_path = None;
            }
        }

        next.language = crate::i18n::normalize_language(&next.language).to_string();
        // The app's settings form does not know the terminal menu choices.
        if next.cli_theme.is_none() {
            next.cli_theme = self.settings.cli_theme.clone();
        }
        if next.cli_bars.is_none() {
            next.cli_bars = self.settings.cli_bars.clone();
        }
        next.cli_command_opt_out = self.settings.cli_command_opt_out;

        let prev = self.settings.clone();
        self.settings = next;
        if let Err(err) = self.save() {
            self.settings = prev;
            return Err(err);
        }

        Ok(self.settings.clone())
    }

    /// Remembers the theme and bar style picked in the terminal menu.
    pub fn set_cli_appearance(&mut self, theme: &str, bars: &str) -> Result<(), ProfileError> {
        let prev = self.settings.clone();
        self.settings.cli_theme = Some(theme.to_string());
        self.settings.cli_bars = Some(bars.to_string());
        if let Err(err) = self.save() {
            self.settings = prev;
            return Err(err);
        }
        Ok(())
    }

    /// Atomically writes `profiles.json` to disk using a temporary file and rename.
    pub fn save(&mut self) -> Result<(), ProfileError> {
        if let Some(parent) = self.config_file.parent() {
            fs::create_dir_all(parent)?;
        }

        let payload = PersistedStore {
            version: SCHEMA_VERSION,
            settings: self.settings.clone(),
            profiles: self.profiles.iter().map(PersistedProfile::from).collect(),
        };

        let json = serde_json::to_string_pretty(&payload)?;
        let tmp_file = self.config_file.with_extension("json.tmp");
        fs::write(&tmp_file, json)?;
        fs::rename(&tmp_file, &self.config_file)?;
        // Our own write must not look like a change made by another process.
        self.file_stamp = file_stamp(&self.config_file);
        Ok(())
    }

    /// Imports the host's existing Claude Desktop / Claude Code session into a new profile.
    /// When `sources` is provided, only the folders it names are imported (auto-detection is skipped).
    pub fn import_existing_account(
        &mut self,
        input: CreateProfileInput,
        sources: Option<ImportSources>,
    ) -> Result<ImportResult, ProfileError> {
        match sources {
            Some(src) => {
                for path in [&src.app_data_claude_dir, &src.claude_code_dir].into_iter().flatten() {
                    if !path.is_dir() {
                        return Err(ProfileError::Io(std::io::Error::new(
                            std::io::ErrorKind::NotFound,
                            format!("Source folder not found: {}", path.display()),
                        )));
                    }
                }
                self.import_existing_from_sources(
                    input,
                    src.app_data_claude_dir.as_deref(),
                    src.claude_code_dir.as_deref(),
                )
            }
            None => {
                let info = detect_existing_session();
                self.import_existing_from_sources(
                    input,
                    info.app_data_claude_dir.as_deref(),
                    info.claude_code_dir.as_deref(),
                )
            }
        }
    }

    /// Imports session directories from explicit source paths into a new isolated profile.
    pub fn import_existing_from_sources(
        &mut self,
        input: CreateProfileInput,
        source_app_data_claude: Option<&Path>,
        source_claude_config: Option<&Path>,
    ) -> Result<ImportResult, ProfileError> {
        let valid_app_data = source_app_data_claude.filter(|p| p.is_dir());
        let valid_claude_cfg = source_claude_config.filter(|p| p.is_dir());

        if valid_app_data.is_none() && valid_claude_cfg.is_none() {
            return Err(ProfileError::NoExistingSessionFound);
        }

        let profile = self.create_profile(input)?;
        let mut copied_files = 0usize;
        let mut imported_app_data = false;
        let mut imported_claude_config = false;

        let copy_outcome: Result<(), std::io::Error> = (|| {
            if let Some(src) = valid_app_data {
                let dst = profile.app_data_dir.join("Claude");
                copied_files += copy_dir_filtered(src, &dst, APP_DATA_SKIP_NAMES)?;
                imported_app_data = true;
            }
            if let Some(src) = valid_claude_cfg {
                copied_files += copy_dir_filtered(src, &profile.claude_config_dir, CLAUDE_DIR_SKIP_NAMES)?;
                imported_claude_config = true;
            }
            Ok(())
        })();

        if let Err(err) = copy_outcome {
            let _ = self.delete_profile(&profile.id, true);
            if let Some(locked) = err
                .get_ref()
                .and_then(|inner| inner.downcast_ref::<LockedFile>())
            {
                return Err(ProfileError::SourceLocked(locked.0.display().to_string()));
            }
            return Err(ProfileError::Io(err));
        }

        Ok(ImportResult {
            profile,
            imported_app_data,
            imported_claude_config,
            copied_files,
        })
    }
}

const APP_DATA_SKIP_NAMES: &[&str] = &[
    "vm_bundles",
    "Cache",
    "Code Cache",
    "GPUCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "Crashpad",
    "logs",
    "SingletonLock",
    "SingletonCookie",
    "SingletonSocket",
    "lockfile",
    "LOCK",
];

const CLAUDE_DIR_SKIP_NAMES: &[&str] = &["logs", "SingletonLock", "lockfile", "LOCK"];

/// Marker error: a source file is held open by another process.
#[derive(Debug)]
struct LockedFile(PathBuf);

impl std::fmt::Display for LockedFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "file locked: {}", self.0.display())
    }
}

impl std::error::Error for LockedFile {}

/// True for Windows sharing / lock violations (os error 32 and 33).
/// Always false elsewhere (errno 32/33 mean EPIPE/EDOM on Unix).
pub(crate) fn is_sharing_violation(err: &std::io::Error) -> bool {
    #[cfg(windows)]
    {
        matches!(err.raw_os_error(), Some(32) | Some(33))
    }
    #[cfg(not(windows))]
    {
        let _ = err;
        false
    }
}

/// Detects existing Claude Desktop (`%APPDATA%/Claude`) and Claude Code (`~/.claude`) directories.
pub fn detect_existing_session() -> ExistingSessionInfo {
    let app_data_claude_dir = crate::import_check::detect_desktop_data_dir();

    let claude_code_dir = dirs::home_dir()
        .map(|d| d.join(".claude"))
        .filter(|p| p.is_dir());

    ExistingSessionInfo {
        app_data_claude_dir,
        claude_code_dir,
    }
}

fn copy_dir_filtered(
    src: &Path,
    dst: &Path,
    skip_names: &[&str],
) -> Result<usize, std::io::Error> {
    fs::create_dir_all(dst)?;
    let mut copied = 0usize;

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();
        if skip_names
            .iter()
            .any(|skip| name_str.eq_ignore_ascii_case(skip))
        {
            continue;
        }

        let src_path = entry.path();
        let dst_path = dst.join(&file_name);
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            copied += copy_dir_filtered(&src_path, &dst_path, skip_names)?;
        } else if file_type.is_file() {
            if let Err(err) = fs::copy(&src_path, &dst_path) {
                if is_sharing_violation(&err) {
                    return Err(std::io::Error::new(err.kind(), LockedFile(src_path)));
                }
                return Err(err);
            }
            copied += 1;
        }
    }

    Ok(copied)
}

/// Applies or removes the OS startup entry for the launcher (Windows HKCU Run key).
pub fn apply_launch_at_startup(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let run_key = hkcu
            .open_subkey_with_flags(
                r"Software\Microsoft\Windows\CurrentVersion\Run",
                KEY_SET_VALUE,
            )
            .map_err(|e| format!("Could not open the Windows Run key: {e}"))?;

        const VALUE_NAME: &str = "ClaudeMultiLauncher";
        if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| format!("Could not resolve the executable path: {e}"))?;
            let command = format!("\"{}\"", exe.display());
            run_key
                .set_value(VALUE_NAME, &command)
                .map_err(|e| format!("Could not enable launch at startup: {e}"))?;
        } else {
            let _ = run_key.delete_value(VALUE_NAME);
        }
    }

    #[cfg(target_os = "macos")]
    {
        let home = dirs::home_dir()
            .ok_or_else(|| "Could not find the home folder.".to_string())?;
        let plist = launch_agent_path(&home);
        if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| format!("Could not resolve the executable path: {e}"))?;
            if let Some(dir) = plist.parent() {
                fs::create_dir_all(dir)
                    .map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
            }
            fs::write(&plist, launch_agent_plist(&exe))
                .map_err(|e| format!("Could not enable launch at startup: {e}"))?;
        } else if plist.exists() {
            fs::remove_file(&plist)
                .map_err(|e| format!("Could not disable launch at startup: {e}"))?;
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let _ = enabled;

    Ok(())
}

/// Label of the macOS LaunchAgent (same as the bundle identifier).
#[cfg(any(target_os = "macos", test))]
const LAUNCH_AGENT_LABEL: &str = "io.github.claude-switcher.launcher";

/// `~/Library/LaunchAgents/<label>.plist`, read by launchd at login.
#[cfg(any(target_os = "macos", test))]
fn launch_agent_path(home: &Path) -> PathBuf {
    home.join("Library")
        .join("LaunchAgents")
        .join(format!("{LAUNCH_AGENT_LABEL}.plist"))
}

/// LaunchAgent plist starting `exe` once at login.
#[cfg(any(target_os = "macos", test))]
fn launch_agent_plist(exe: &Path) -> String {
    let exe = exe
        .to_string_lossy()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LAUNCH_AGENT_LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{exe}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#
    )
}

/// Resolves the OS-specific base directory for `ClaudeLauncher`.
pub fn resolve_base_dir() -> PathBuf {
    if let Some(local_data) = dirs::data_local_dir() {
        return local_data.join(APP_DIR_NAME);
    }
    if let Some(config_dir) = dirs::config_dir() {
        return config_dir.join(APP_DIR_NAME);
    }
    if let Some(home) = dirs::home_dir() {
        return home.join(".claude-launcher");
    }
    PathBuf::from(".claude-launcher")
}

fn ensure_profile_dirs(profile: &Profile) -> Result<(), std::io::Error> {
    fs::create_dir_all(&profile.app_data_dir)?;
    fs::create_dir_all(&profile.claude_config_dir)?;
    Ok(())
}

fn is_direct_child(parent: &Path, child: &Path) -> bool {
    child.parent() == Some(parent)
}

/// Profile name rule shared by the app and the terminal command.
pub fn validate_name(raw: &str) -> Result<String, ProfileError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ProfileError::EmptyName);
    }
    Ok(trimmed.to_string())
}

/// Badge color rule (`#RRGGBB`) shared by the app and the terminal command.
pub fn validate_hex_color(raw: &str) -> Result<String, ProfileError> {
    let trimmed = raw.trim();
    let hex = trimmed.strip_prefix('#');
    let valid = matches!(
        hex,
        Some(digits) if digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit())
    );
    if !valid {
        return Err(ProfileError::InvalidBadgeColor(trimmed.to_string()));
    }
    Ok(trimmed.to_ascii_uppercase())
}

fn pick_default_color(index: usize) -> String {
    DEFAULT_BADGE_COLORS[index % DEFAULT_BADGE_COLORS.len()].to_string()
}

/// Checks the names of a profile's extra environment variables and drops the
/// empty values. Shared by the app and the terminal command.
pub fn validate_env_vars(
    vars: BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, ProfileError> {
    let mut clean = BTreeMap::new();
    for (name, value) in vars {
        let name = name.trim().to_string();
        let valid = !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with(|c: char| c.is_ascii_digit());
        if !valid || name.eq_ignore_ascii_case("CLAUDE_CONFIG_DIR") {
            return Err(ProfileError::InvalidEnvVar(name));
        }
        if !value.is_empty() {
            clean.insert(name, value);
        }
    }
    Ok(clean)
}

/// Converts a display name into a clean URL/filesystem-safe slug.
pub fn slugify_name(name: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;

    for ch in name.chars() {
        let mapped = match ch {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' | 'À' | 'Á' | 'Â' | 'Ä' | 'Ã' | 'Å' => Some('a'),
            'ç' | 'Ç' => Some('c'),
            'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' | 'Ê' | 'Ë' => Some('e'),
            'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' | 'Î' | 'Ï' => Some('i'),
            'ñ' | 'Ñ' => Some('n'),
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' | 'Ò' | 'Ó' | 'Ô' | 'Ö' | 'Õ' => Some('o'),
            'ù' | 'ú' | 'û' | 'ü' | 'Ù' | 'Ú' | 'Û' | 'Ü' => Some('u'),
            'ý' | 'ÿ' | 'Ý' => Some('y'),
            c if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase()),
            _ => None,
        };

        match mapped {
            Some(c) => {
                slug.push(c);
                prev_dash = false;
            }
            None if !slug.is_empty() && !prev_dash => {
                slug.push('-');
                prev_dash = true;
            }
            None => {}
        }
    }

    while slug.ends_with('-') {
        slug.pop();
    }

    if slug.is_empty() {
        "profile".to_string()
    } else {
        slug
    }
}

fn unique_slug(name: &str, existing_ids: &HashSet<&str>) -> String {
    let base = slugify_name(name);
    if !existing_ids.contains(base.as_str()) {
        return base;
    }

    let mut suffix = 2usize;
    loop {
        let candidate = format!("{base}-{suffix}");
        if !existing_ids.contains(candidate.as_str()) {
            return candidate;
        }
        suffix += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_base_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("claude-launcher-test-{label}-{nanos}"))
    }

    #[test]
    fn slugify_handles_accents_spaces_and_symbols() {
        assert_eq!(slugify_name("Pro 1 - Perso"), "pro-1-perso");
        assert_eq!(slugify_name("Équipe & Développement"), "equipe-developpement");
        assert_eq!(slugify_name("!!!"), "profile");
    }

    #[test]
    fn crud_and_persistence_roundtrip() {
        let base_dir = temp_base_dir("crud");
        let mut store = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();
        assert!(store.list_profiles().is_empty());

        let p1 = store
            .create_profile(CreateProfileInput {
                name: "Pro 1 - Perso".into(),
                badge_color: None,
            })
            .unwrap();
        assert_eq!(p1.id, "pro-1-perso");
        assert!(p1.app_data_dir.is_dir());
        assert!(p1.claude_config_dir.is_dir());
        assert_eq!(p1.status, ProfileStatus::Stopped);

        // Duplicate display name produces a distinct slug ID.
        let p2 = store
            .create_profile(CreateProfileInput {
                name: "Pro 1 - Perso".into(),
                badge_color: Some("#3b82f6".into()),
            })
            .unwrap();
        assert_eq!(p2.id, "pro-1-perso-2");
        assert_eq!(p2.badge_color, "#3B82F6");

        // Reload from disk and verify persistence.
        let reloaded = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();
        assert_eq!(reloaded.list_profiles().len(), 2);
        assert_eq!(reloaded.get_profile("pro-1-perso").unwrap().name, "Pro 1 - Perso");

        // Update profile.
        let updated = store
            .update_profile(UpdateProfileInput {
                id: "pro-1-perso".into(),
                name: Some("Principal".into()),
                badge_color: Some("#10b981".into()),
            })
            .unwrap();
        assert_eq!(updated.name, "Principal");
        assert_eq!(updated.badge_color, "#10B981");

        // Settings with master profile.
        let settings = store
            .update_settings(AppSettings {
                claude_executable_path: Some(PathBuf::from("C:\\Claude\\claude.exe")),
                launch_at_startup: true,
                master_profile_id: Some("pro-1-perso".into()),
                sync_options: SyncSettings {
                    sync_claude_md: true,
                    sync_mcp_servers: true,
                    sync_skills_and_commands: false,
                },
                language: "fr".into(),
                window_blur: 12,
                window_opacity: 70,
                check_updates: false,
                live_usage: false,
                ..AppSettings::default()
            })
            .unwrap();
        assert!(settings.launch_at_startup);
        assert_eq!(settings.language, "fr");
        assert_eq!(settings.window_blur, 12);
        assert_eq!(settings.window_opacity, 70);

        // Deleting master profile clears master_profile_id and deletes directory.
        store.delete_profile("pro-1-perso", true).unwrap();
        assert!(store.get_profile("pro-1-perso").is_none());
        assert_eq!(store.settings().master_profile_id, None);
        assert!(!base_dir.join("profiles").join("pro-1-perso").exists());

        let _ = fs::remove_dir_all(&base_dir);
    }

    #[test]
    fn rejects_invalid_inputs() {
        let base_dir = temp_base_dir("validation");
        let mut store = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();

        let empty_err = store
            .create_profile(CreateProfileInput {
                name: "   ".into(),
                badge_color: None,
            })
            .unwrap_err();
        assert!(matches!(empty_err, ProfileError::EmptyName));

        let color_err = store
            .create_profile(CreateProfileInput {
                name: "Travail".into(),
                badge_color: Some("red".into()),
            })
            .unwrap_err();
        assert!(matches!(color_err, ProfileError::InvalidBadgeColor(_)));

        let master_err = store
            .update_settings(AppSettings {
                master_profile_id: Some("missing".into()),
                ..AppSettings::default()
            })
            .unwrap_err();
        assert!(matches!(master_err, ProfileError::MasterProfileNotFound(_)));

        let _ = fs::remove_dir_all(&base_dir);
    }

    #[test]
    fn imports_existing_session_without_heavy_caches() {
        let base_dir = temp_base_dir("import");
        let src_app_data = base_dir.join("host-appdata-claude");
        let src_claude_cfg = base_dir.join("host-dot-claude");

        fs::create_dir_all(src_app_data.join("Local Storage")).unwrap();
        fs::create_dir_all(src_app_data.join("vm_bundles")).unwrap();
        fs::create_dir_all(src_app_data.join("Cache")).unwrap();
        fs::write(src_app_data.join("Cookies"), b"cookie-data").unwrap();
        fs::write(src_app_data.join("Local Storage").join("data.ldb"), b"ls").unwrap();
        fs::write(src_app_data.join("vm_bundles").join("huge.bin"), b"skip").unwrap();
        fs::write(src_app_data.join("Cache").join("tmp.bin"), b"skip").unwrap();

        fs::create_dir_all(src_claude_cfg.join("skills")).unwrap();
        fs::write(src_claude_cfg.join(".credentials.json"), b"{\"token\":true}").unwrap();
        fs::write(src_claude_cfg.join("skills").join("skill.md"), b"# skill").unwrap();

        let mut store = ProfileStore::load_from_base_dir(base_dir.join("launcher")).unwrap();
        let imported = store
            .import_existing_from_sources(
                CreateProfileInput {
                    name: "Compte Importé".into(),
                    badge_color: Some("#2563EB".into()),
                },
                Some(&src_app_data),
                Some(&src_claude_cfg),
            )
            .unwrap();

        assert!(imported.imported_app_data);
        assert!(imported.imported_claude_config);
        assert_eq!(imported.copied_files, 4);
        assert!(imported.profile.app_data_dir.join("Claude").join("Cookies").is_file());
        assert!(imported
            .profile
            .app_data_dir
            .join("Claude")
            .join("Local Storage")
            .join("data.ldb")
            .is_file());
        assert!(!imported.profile.app_data_dir.join("Claude").join("vm_bundles").exists());
        assert!(!imported.profile.app_data_dir.join("Claude").join("Cache").exists());
        assert!(imported
            .profile
            .claude_config_dir
            .join(".credentials.json")
            .is_file());
        assert!(imported
            .profile
            .claude_config_dir
            .join("skills")
            .join("skill.md")
            .is_file());

        let _ = fs::remove_dir_all(&base_dir);
    }

    #[test]
    fn imports_from_custom_named_folder_and_rejects_missing_one() {
        let base_dir = temp_base_dir("import-custom");
        let custom_app_data = base_dir.join("Claude-Compte2");
        fs::create_dir_all(custom_app_data.join("Local Storage")).unwrap();
        fs::write(custom_app_data.join("Cookies"), b"cookie").unwrap();

        let mut store = ProfileStore::load_from_base_dir(base_dir.join("launcher")).unwrap();
        let imported = store
            .import_existing_account(
                CreateProfileInput {
                    name: "Compte 2".into(),
                    badge_color: None,
                },
                Some(ImportSources {
                    app_data_claude_dir: Some(custom_app_data.clone()),
                    claude_code_dir: None,
                }),
            )
            .unwrap();
        assert!(imported.imported_app_data);
        assert!(!imported.imported_claude_config);
        assert!(imported.profile.app_data_dir.join("Claude").join("Cookies").is_file());

        let err = store
            .import_existing_account(
                CreateProfileInput {
                    name: "Compte 3".into(),
                    badge_color: None,
                },
                Some(ImportSources {
                    app_data_claude_dir: Some(base_dir.join("does-not-exist")),
                    claude_code_dir: None,
                }),
            )
            .unwrap_err();
        assert!(matches!(err, ProfileError::Io(_)));
        assert_eq!(store.list_profiles().len(), 1);
    }

    #[test]
    fn reloads_profiles_created_by_another_process() {
        let base_dir = temp_base_dir("reload");
        let mut app = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();
        app.create_profile(CreateProfileInput { name: "App".into(), badge_color: None })
            .unwrap();
        // Our own write is not a change from elsewhere.
        assert!(!app.reload_if_changed());

        // The terminal command loads the same file and adds a profile.
        let mut cli = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();
        cli.create_profile(CreateProfileInput { name: "Terminal".into(), badge_color: None })
            .unwrap();

        assert!(app.reload_if_changed());
        let names: Vec<&str> = app.list_profiles().iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["App", "Terminal"]);
        // A later save by the app keeps the terminal's profile.
        app.create_profile(CreateProfileInput { name: "Third".into(), badge_color: None })
            .unwrap();
        let reread = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();
        assert_eq!(reread.list_profiles().len(), 3);
        let _ = fs::remove_dir_all(base_dir);
    }

    #[test]
    fn env_var_rules_are_shared() {
        let mut vars = BTreeMap::new();
        vars.insert(" GOOD_1 ".to_string(), "x".to_string());
        vars.insert("EMPTY".to_string(), String::new());
        let clean = validate_env_vars(vars).unwrap();
        assert_eq!(clean.len(), 1);
        assert_eq!(clean.get("GOOD_1").map(String::as_str), Some("x"));
        for bad in ["1BAD", "BAD-NAME", "claude_config_dir", ""] {
            let mut vars = BTreeMap::new();
            vars.insert(bad.to_string(), "x".to_string());
            assert!(matches!(validate_env_vars(vars), Err(ProfileError::InvalidEnvVar(_))), "{bad}");
        }
    }

    #[test]
    fn records_recent_cli_dirs_and_validates_env_vars() {
        let base_dir = temp_base_dir("cli-env");
        let mut store = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();
        let p = store
            .create_profile(CreateProfileInput { name: "Env".into(), badge_color: None })
            .unwrap();

        for d in ["C:/a", "C:/b", "C:/A/", "C:/c"] {
            store.record_cli_dir(&p.id, Path::new(d)).unwrap();
        }
        let dirs: Vec<String> = store.get_profile(&p.id).unwrap().cli_recent_dirs.iter()
            .map(|d| d.to_string_lossy().into_owned()).collect();
        assert_eq!(dirs, vec!["C:/c", "C:/A/", "C:/b"]);

        let mut vars = BTreeMap::new();
        vars.insert("DISABLE_TELEMETRY".to_string(), "1".to_string());
        vars.insert("EMPTY_ONE".to_string(), String::new());
        let updated = store.set_profile_env(&p.id, vars, true).unwrap();
        assert_eq!(updated.env_vars.len(), 1);
        assert!(updated.env_apply_to_desktop);

        let mut bad = BTreeMap::new();
        bad.insert("CLAUDE_CONFIG_DIR".to_string(), "x".to_string());
        assert!(store.set_profile_env(&p.id, bad, false).is_err());

        let reloaded = ProfileStore::load_from_base_dir(base_dir).unwrap();
        let r = reloaded.get_profile(&p.id).unwrap();
        assert_eq!(r.cli_recent_dirs.len(), 3);
        assert_eq!(r.env_vars.get("DISABLE_TELEMETRY").map(String::as_str), Some("1"));
    }

    #[test]
    fn launch_agent_plist_is_well_formed() {
        let path = launch_agent_path(Path::new("/Users/me"));
        assert_eq!(
            path,
            Path::new("/Users/me/Library/LaunchAgents/io.github.claude-switcher.launcher.plist")
        );
        let plist = launch_agent_plist(Path::new(
            "/Applications/A & B.app/Contents/MacOS/claude-multi-launcher",
        ));
        assert!(plist.contains("<string>/Applications/A &amp; B.app/Contents/MacOS/claude-multi-launcher</string>"));
        assert!(plist.contains("<key>RunAtLoad</key>"));
    }

    #[test]
    fn settings_without_appearance_fields_use_defaults() {
        let json = r#"{"claudeExecutablePath":null,"launchAtStartup":false,"masterProfileId":null}"#;
        let settings: AppSettings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.window_blur, DEFAULT_WINDOW_BLUR);
        assert_eq!(settings.window_opacity, DEFAULT_WINDOW_OPACITY);
        assert!(settings.check_updates);
    }
}
