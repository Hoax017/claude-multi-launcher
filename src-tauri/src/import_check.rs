//! Structural validation of user-chosen import source folders.
//!
//! Tells the user whether a folder looks like a Claude Desktop data folder
//! (Electron user data) or a Claude Code config folder (`~/.claude`), whether
//! it holds a signed-in session, and suggests a better folder when possible.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

/// Which kind of source folder is being checked.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SourceKind {
    ClaudeDesktop,
    ClaudeCode,
}

/// Overall verdict for a folder.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CheckLevel {
    Ok,
    Warning,
    Error,
}

/// One expected item and whether it was found.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CheckItem {
    pub label: String,
    pub found: bool,
    /// True when this item is needed to carry over the signed-in session.
    pub required: bool,
}

/// Result of inspecting a candidate source folder.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceInspection {
    pub kind: SourceKind,
    pub path: PathBuf,
    pub level: CheckLevel,
    pub summary: String,
    pub items: Vec<CheckItem>,
    /// A folder that looks like a better match, when one was found nearby.
    pub suggestion: Option<PathBuf>,
    /// Last modification time of the session file (ms since epoch), if any.
    pub session_updated_at_ms: Option<u64>,
    /// True when a Claude instance currently holds this folder open.
    pub in_use: bool,
}

const DESKTOP_GENERAL_MARKERS: &[&str] = &[
    "Local State",
    "Preferences",
    "IndexedDB",
    "config.json",
    "claude_desktop_config.json",
];

const CODE_GENERAL_MARKERS: &[&str] = &["settings.json", "CLAUDE.md", "projects", "history.jsonl"];

/// Inspects `path` as a source folder of the given kind.
pub fn inspect_source(path: &Path, kind: SourceKind) -> SourceInspection {
    let mut result = SourceInspection {
        kind,
        path: path.to_path_buf(),
        level: CheckLevel::Error,
        summary: String::new(),
        items: Vec::new(),
        suggestion: None,
        session_updated_at_ms: None,
        in_use: false,
    };

    if !path.is_dir() {
        result.summary = "Ce dossier n'existe pas.".into();
        return result;
    }

    match kind {
        SourceKind::ClaudeDesktop => inspect_desktop(path, &mut result),
        SourceKind::ClaudeCode => inspect_code(path, &mut result),
    }
    result
}

fn inspect_desktop(path: &Path, out: &mut SourceInspection) {
    let cookies = [path.join("Network").join("Cookies"), path.join("Cookies")]
        .into_iter()
        .find(|p| p.is_file());
    let local_storage = path.join("Local Storage").is_dir();

    out.items.push(CheckItem {
        label: if cfg!(windows) {
            "Cookies (Network\\Cookies)"
        } else {
            "Cookies (Network/Cookies)"
        }
        .into(),
        found: cookies.is_some(),
        required: true,
    });
    out.items.push(CheckItem {
        label: "Local Storage".into(),
        found: local_storage,
        required: true,
    });
    for marker in DESKTOP_GENERAL_MARKERS {
        out.items.push(CheckItem {
            label: (*marker).into(),
            found: path.join(marker).exists(),
            required: false,
        });
    }
    out.session_updated_at_ms = cookies.as_deref().and_then(modified_ms);

    let general_found = DESKTOP_GENERAL_MARKERS
        .iter()
        .filter(|m| path.join(m).exists())
        .count();

    if cookies.is_some() && local_storage {
        out.in_use = desktop_folder_in_use(path, cookies.as_deref());
        if out.in_use {
            out.level = CheckLevel::Error;
            out.summary = "Dossier valide, mais Claude est ouvert sur ce dossier : fermez-le (y compris dans la zone de notification) puis cliquez sur Revérifier.".into();
        } else {
            out.level = CheckLevel::Ok;
            out.summary = "Dossier Claude Desktop valide : une session est présente.".into();
        }
        return;
    }

    out.suggestion = suggest_desktop_folder(path);

    if path.join(".credentials.json").is_file() {
        out.summary =
            "Ce dossier ressemble à un dossier Claude Code (~/.claude), pas à Claude Desktop.".into();
    } else if has_redirect_marker(path) {
        out.summary = "Ce dossier est vide : Claude a déplacé ses données ailleurs.".into();
    } else if general_found > 0 {
        out.level = CheckLevel::Warning;
        out.summary =
            "Dossier Claude Desktop reconnu, mais aucune session connectée (cookies absents).".into();
    } else {
        out.summary = "Ce dossier ne ressemble pas à un dossier de données Claude Desktop.".into();
    }
    if out.suggestion.is_some() {
        out.summary.push_str(" Un dossier plus probable a été trouvé.");
    }
}

fn inspect_code(path: &Path, out: &mut SourceInspection) {
    let credentials = path.join(".credentials.json");
    // macOS: Claude Code keeps its OAuth token in the Keychain, not in
    // `.credentials.json`, so the file is optional there.
    out.items.push(CheckItem {
        label: ".credentials.json".into(),
        found: credentials.is_file(),
        required: cfg!(not(target_os = "macos")),
    });
    #[cfg(target_os = "macos")]
    let in_keychain = keychain::has_code_credentials(path);
    #[cfg(target_os = "macos")]
    out.items.push(CheckItem {
        label: "Identifiants dans le Trousseau macOS".into(),
        found: in_keychain,
        required: false,
    });
    for marker in CODE_GENERAL_MARKERS {
        out.items.push(CheckItem {
            label: (*marker).into(),
            found: path.join(marker).exists(),
            required: false,
        });
    }
    out.session_updated_at_ms = modified_ms(&credentials);

    let general_found = CODE_GENERAL_MARKERS
        .iter()
        .filter(|m| path.join(m).exists())
        .count();

    if credentials.is_file() {
        out.level = CheckLevel::Ok;
        out.summary = "Dossier Claude Code valide : identifiants présents.".into();
        return;
    }

    #[cfg(target_os = "macos")]
    if in_keychain || general_found > 0 {
        out.level = CheckLevel::Warning;
        out.summary = if in_keychain {
            "Identifiants stockés dans le Trousseau macOS : reconnexion requise dans le profil (/login). Les réglages seront importés."
        } else {
            "Dossier Claude Code reconnu, sans identifiants dans le Trousseau macOS : reconnexion requise dans le profil (/login)."
        }
        .into();
        return;
    }

    let child = path.join(".claude");
    if child.join(".credentials.json").is_file() {
        out.suggestion = Some(child);
    }

    if path.join("Local State").exists() {
        out.summary =
            "Ce dossier ressemble à un dossier Claude Desktop, pas à Claude Code (~/.claude).".into();
    } else if general_found > 0 {
        out.level = CheckLevel::Warning;
        out.summary =
            "Dossier Claude Code reconnu, mais sans identifiants (.credentials.json absent).".into();
    } else {
        out.summary = "Ce dossier ne ressemble pas à un dossier Claude Code.".into();
    }
    if out.suggestion.is_some() {
        out.summary.push_str(" Un dossier plus probable a été trouvé.");
    }
}

/// True when `path` contains a `.user-data-left.*` redirect marker left by Claude.
fn has_redirect_marker(path: &Path) -> bool {
    redirect_suffix(path).is_some()
}

fn redirect_suffix(path: &Path) -> Option<String> {
    fs::read_dir(path).ok()?.flatten().find_map(|e| {
        e.file_name()
            .to_string_lossy()
            .strip_prefix(".user-data-left.")
            .map(str::to_owned)
    })
}

fn looks_like_desktop_session(path: &Path) -> bool {
    path.join("Local Storage").is_dir()
        && (path.join("Network").join("Cookies").is_file() || path.join("Cookies").is_file())
}

/// Looks for a better Claude Desktop folder near the chosen one.
fn suggest_desktop_folder(path: &Path) -> Option<PathBuf> {
    // Redirect marker: data moved to %LOCALAPPDATA%\Claude-Data\<suffix>.
    if let Some(suffix) = redirect_suffix(path) {
        if let Some(candidate) = dirs::data_local_dir().map(|d| d.join("Claude-Data").join(&suffix)) {
            if looks_like_desktop_session(&candidate) {
                return Some(candidate);
            }
        }
    }

    // Parent folder chosen: look one level down (e.g. Claude-Data, AppData\Roaming).
    let mut children: Vec<PathBuf> = fs::read_dir(path)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    children.sort();
    children.into_iter().find(|c| looks_like_desktop_session(c))
}

/// Electron holds `lockfile` and the cookie DB open while the app runs.
#[cfg(windows)]
fn desktop_folder_in_use(path: &Path, cookies: Option<&Path>) -> bool {
    [Some(path.join("lockfile")), cookies.map(Path::to_path_buf)]
        .into_iter()
        .flatten()
        .filter(|p| p.is_file())
        .any(|p| match fs::File::open(&p) {
            Ok(_) => false,
            Err(err) => crate::profiles::is_sharing_violation(&err),
        })
}

/// Unix has no mandatory file locks: Chromium instead leaves a `SingletonLock`
/// symlink (target `<hostname>-<pid>`) in the user-data folder while it runs.
#[cfg(unix)]
fn desktop_folder_in_use(path: &Path, _cookies: Option<&Path>) -> bool {
    singleton_lock_pid(path).is_some_and(crate::launcher::is_pid_alive)
}

/// PID stored in the `SingletonLock` symlink of a Chromium user-data folder.
#[cfg(unix)]
pub(crate) fn singleton_lock_pid(dir: &Path) -> Option<u32> {
    let target = fs::read_link(dir.join("SingletonLock")).ok()?;
    parse_singleton_target(&target.to_string_lossy())
}

#[cfg(any(unix, test))]
fn parse_singleton_target(target: &str) -> Option<u32> {
    target.rsplit('-').next()?.parse().ok().filter(|pid| *pid > 0)
}

/// Claude Code credentials in the macOS Keychain.
///
/// Claude Code stores its OAuth token as a generic password, account `$USER`,
/// service `Claude Code-credentials` when `CLAUDE_CONFIG_DIR` is unset, or
/// `Claude Code-credentials-<first 8 hex of sha256(CLAUDE_CONFIG_DIR)>` when it
/// is set (the launcher always sets it for its profiles).
#[cfg(any(target_os = "macos", test))]
pub(crate) mod keychain {
    use std::path::Path;

    const BASE_SERVICE: &str = "Claude Code-credentials";

    /// Keychain service name used by Claude Code for a given `CLAUDE_CONFIG_DIR`.
    pub(crate) fn service_name(config_dir: Option<&str>) -> String {
        use sha2::{Digest, Sha256};
        match config_dir {
            None => BASE_SERVICE.to_string(),
            Some(dir) => {
                let digest = Sha256::digest(dir.as_bytes());
                let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
                format!("{BASE_SERVICE}-{}", &hex[..8])
            }
        }
    }

    /// Candidate service names for a source folder: the default `~/.claude`
    /// is normally used without `CLAUDE_CONFIG_DIR`, any other folder with it.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) fn candidate_services(path: &Path, home: Option<&Path>) -> Vec<String> {
        let mut out = Vec::new();
        if home.is_some_and(|h| h.join(".claude") == path) {
            out.push(service_name(None));
        }
        out.push(service_name(Some(&path.to_string_lossy())));
        out
    }

    /// True when a Claude Code credentials item exists for `path`. Only the
    /// item attributes are queried (no `-w`), so no secret is read and no
    /// access prompt is shown.
    #[cfg(target_os = "macos")]
    pub(crate) fn has_code_credentials(path: &Path) -> bool {
        let Some(account) = std::env::var_os("USER") else {
            return false;
        };
        let home = dirs::home_dir();
        candidate_services(path, home.as_deref()).iter().any(|service| {
            std::process::Command::new("/usr/bin/security")
                .args(["find-generic-password", "-s", service, "-a"])
                .arg(&account)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
        })
    }
}

fn modified_ms(path: &Path) -> Option<u64> {
    let modified = fs::metadata(path).ok()?.modified().ok()?;
    let ms = modified.duration_since(UNIX_EPOCH).ok()?.as_millis();
    u64::try_from(ms).ok()
}

/// Finds the most likely Claude Desktop data folder on this machine.
///
/// Order: `%APPDATA%\Claude` when it holds a session, then the folder its
/// redirect marker points to, then any `%LOCALAPPDATA%\Claude-Data\*` folder.
pub fn detect_desktop_data_dir() -> Option<PathBuf> {
    let roaming = dirs::config_dir().map(|d| d.join("Claude"));
    if let Some(dir) = roaming.as_ref() {
        if looks_like_desktop_session(dir) {
            return Some(dir.clone());
        }
        if let Some(found) = dir.is_dir().then(|| suggest_desktop_folder(dir)).flatten() {
            return Some(found);
        }
    }
    let data_root = dirs::data_local_dir()?.join("Claude-Data");
    suggest_desktop_folder(&data_root).or_else(|| roaming.filter(|d| d.is_dir()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cml-check-{}-{}-{}",
            label,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make_desktop_session(dir: &Path) {
        fs::create_dir_all(dir.join("Network")).unwrap();
        fs::create_dir_all(dir.join("Local Storage")).unwrap();
        fs::write(dir.join("Network").join("Cookies"), b"c").unwrap();
        fs::write(dir.join("Local State"), b"{}").unwrap();
    }

    #[test]
    fn desktop_folder_with_session_is_ok() {
        let dir = temp_dir("desk-ok");
        make_desktop_session(&dir);
        let r = inspect_source(&dir, SourceKind::ClaudeDesktop);
        assert_eq!(r.level, CheckLevel::Ok);
        assert!(r.session_updated_at_ms.is_some());
    }

    #[test]
    fn desktop_folder_without_cookies_is_warning() {
        let dir = temp_dir("desk-warn");
        fs::write(dir.join("Local State"), b"{}").unwrap();
        let r = inspect_source(&dir, SourceKind::ClaudeDesktop);
        assert_eq!(r.level, CheckLevel::Warning);
    }

    #[test]
    fn parent_folder_suggests_child_session() {
        let dir = temp_dir("desk-parent");
        let child = dir.join("claude_pkg");
        make_desktop_session(&child);
        let r = inspect_source(&dir, SourceKind::ClaudeDesktop);
        assert_eq!(r.level, CheckLevel::Error);
        assert_eq!(r.suggestion, Some(child));
    }

    #[test]
    fn code_folder_checks_credentials_and_detects_wrong_kind() {
        let dir = temp_dir("code");
        fs::write(dir.join(".credentials.json"), b"{}").unwrap();
        assert_eq!(inspect_source(&dir, SourceKind::ClaudeCode).level, CheckLevel::Ok);
        let desk = inspect_source(&dir, SourceKind::ClaudeDesktop);
        assert_eq!(desk.level, CheckLevel::Error);
        assert!(desk.summary.contains("Claude Code"));

        let desktop_dir = temp_dir("code-wrong");
        make_desktop_session(&desktop_dir);
        let r = inspect_source(&desktop_dir, SourceKind::ClaudeCode);
        assert_eq!(r.level, CheckLevel::Error);
        assert!(r.summary.contains("Claude Desktop"));
    }

    #[test]
    fn parses_singleton_lock_target() {
        assert_eq!(parse_singleton_target("Mac-Book-Pro.local-4242"), Some(4242));
        assert_eq!(parse_singleton_target("host-0"), None);
        assert_eq!(parse_singleton_target("garbage"), None);
    }

    #[test]
    fn keychain_service_names_match_claude_code() {
        // printf '%s' "/some/dir" | shasum -a 256 | cut -c1-8
        assert_eq!(keychain::service_name(None), "Claude Code-credentials");
        assert_eq!(
            keychain::service_name(Some("/some/dir")),
            "Claude Code-credentials-e2590a4e"
        );
        let home = Path::new("/Users/me");
        let default = keychain::candidate_services(Path::new("/Users/me/.claude"), Some(home));
        assert_eq!(default[0], "Claude Code-credentials");
        assert_eq!(default.len(), 2);
        let other = keychain::candidate_services(Path::new("/some/dir"), Some(home));
        assert_eq!(other, vec![keychain::service_name(Some("/some/dir"))]);
    }

    #[test]
    fn missing_folder_is_error() {
        let r = inspect_source(Path::new("Z:/does/not/exist/cml"), SourceKind::ClaudeCode);
        assert_eq!(r.level, CheckLevel::Error);
    }
}
