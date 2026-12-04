//! Puts the `claude-launcher` terminal command in the user's PATH, and takes
//! it out again. Used by the app's Settings, by `claude-launcher path ...`
//! and by the Windows installer hooks (`windows/hooks.nsh`).
//!
//! - Windows: the folder of `claude-launcher.exe` is added to the user PATH
//!   (`HKCU\Environment\Path`), then running programs are told about it.
//! - macOS / Linux: a symbolic link `~/.local/bin/claude-launcher` points at
//!   the binary (the folder the Claude Code installer also uses). Linux
//!   packages already install the binary in `/usr/bin`.

use std::path::{Path, PathBuf};

use serde::Serialize;

/// File name of the terminal command next to the app's executable.
#[cfg(windows)]
pub const CLI_BINARY_NAME: &str = "claude-launcher.exe";
#[cfg(not(windows))]
pub const CLI_BINARY_NAME: &str = "claude-launcher";

/// Where the terminal command stands, for the Settings screen.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CliPathStatus {
    /// The `claude-launcher` binary next to the running executable, if found.
    pub binary: Option<PathBuf>,
    /// True when typing `claude-launcher` in a new terminal runs this binary.
    pub installed: bool,
    /// Folder added to the PATH (Windows) or holding the link (macOS/Linux).
    pub path_dir: Option<PathBuf>,
    /// macOS/Linux: the link folder is missing from the PATH of this process.
    pub path_dir_missing_from_path: bool,
}

/// Result of an install or uninstall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathChange {
    Added,
    AlreadyPresent,
    Removed,
    NotPresent,
}

/// The `claude-launcher` binary shipped next to the current executable
/// (the app or the command itself).
pub fn cli_binary() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe = exe.canonicalize().unwrap_or(exe);
    let candidate = exe.parent()?.join(CLI_BINARY_NAME);
    candidate.is_file().then(|| strip_verbatim(candidate))
}

/// `canonicalize` gives `\\?\C:\...` paths on Windows: not for the PATH.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    let raw = path.to_string_lossy();
    match raw.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => path,
    }
}

fn path_key(entry: &str) -> String {
    entry.trim().trim_end_matches(['\\', '/']).to_lowercase()
}

/// True when the `;`-separated `path` (Windows style) contains `dir`.
pub fn path_contains(path: &str, dir: &str) -> bool {
    let key = path_key(dir);
    path.split(';').any(|e| !e.trim().is_empty() && path_key(e) == key)
}

/// `path` with `dir` appended, or `None` when it is already there.
pub fn path_with_dir_added(path: &str, dir: &str) -> Option<String> {
    if path_contains(path, dir) {
        return None;
    }
    let base = path.trim_end_matches(';');
    Some(if base.trim().is_empty() {
        dir.to_string()
    } else {
        format!("{base};{dir}")
    })
}

/// `path` without any entry equal to `dir`, or `None` when it was absent.
pub fn path_with_dir_removed(path: &str, dir: &str) -> Option<String> {
    if !path_contains(path, dir) {
        return None;
    }
    let key = path_key(dir);
    Some(
        path.split(';')
            .filter(|e| !e.trim().is_empty() && path_key(e) != key)
            .collect::<Vec<_>>()
            .join(";"),
    )
}

// ---- Windows ------------------------------------------------------------

#[cfg(windows)]
mod platform {
    use super::*;
    use winreg::enums::{RegType, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
    use winreg::{RegKey, RegValue};

    fn env_key() -> std::io::Result<RegKey> {
        RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Environment", KEY_READ | KEY_WRITE)
    }

    /// The user PATH, unexpanded, with its registry type (kept on write).
    fn read_user_path(key: &RegKey) -> (String, RegType) {
        match key.get_raw_value("Path") {
            Ok(value) => {
                let words: Vec<u16> = value
                    .bytes
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .take_while(|&w| w != 0)
                    .collect();
                (String::from_utf16_lossy(&words), value.vtype)
            }
            Err(_) => (String::new(), RegType::REG_EXPAND_SZ),
        }
    }

    fn write_user_path(key: &RegKey, path: &str, vtype: RegType) -> std::io::Result<()> {
        let bytes: Vec<u8> = path
            .encode_utf16()
            .chain(std::iter::once(0))
            .flat_map(u16::to_le_bytes)
            .collect();
        key.set_raw_value(
            "Path",
            &RegValue {
                bytes: bytes.into(),
                vtype,
            },
        )?;
        broadcast_environment_change();
        Ok(())
    }

    /// Tells Explorer and other programs that the environment changed, so
    /// terminals opened afterwards get the new PATH.
    fn broadcast_environment_change() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
        };
        let name: Vec<u16> = "Environment".encode_utf16().chain(std::iter::once(0)).collect();
        let mut result = 0usize;
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                name.as_ptr() as isize,
                SMTO_ABORTIFHUNG,
                3000,
                &mut result,
            );
        }
    }

    pub fn status() -> CliPathStatus {
        let binary = cli_binary();
        let dir = binary.as_deref().and_then(Path::parent).map(Path::to_path_buf);
        let installed = match (&dir, env_key()) {
            (Some(dir), Ok(key)) => path_contains(&read_user_path(&key).0, &dir.to_string_lossy()),
            _ => false,
        };
        CliPathStatus {
            binary,
            installed,
            path_dir: dir,
            path_dir_missing_from_path: false,
        }
    }

    pub fn install() -> Result<(PathChange, PathBuf), String> {
        let binary = cli_binary().ok_or_else(|| format!("{CLI_BINARY_NAME} not found next to this program."))?;
        let dir = binary.parent().map(Path::to_path_buf).unwrap_or_default();
        let key = env_key().map_err(|e| e.to_string())?;
        let (path, vtype) = read_user_path(&key);
        match path_with_dir_added(&path, &dir.to_string_lossy()) {
            None => Ok((PathChange::AlreadyPresent, dir)),
            Some(next) => {
                write_user_path(&key, &next, vtype).map_err(|e| e.to_string())?;
                Ok((PathChange::Added, dir))
            }
        }
    }

    pub fn uninstall() -> Result<(PathChange, PathBuf), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let dir = cli_binary()
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .or_else(|| exe.parent().map(Path::to_path_buf))
            .unwrap_or_default();
        let key = env_key().map_err(|e| e.to_string())?;
        let (path, vtype) = read_user_path(&key);
        match path_with_dir_removed(&path, &dir.to_string_lossy()) {
            None => Ok((PathChange::NotPresent, dir)),
            Some(next) => {
                write_user_path(&key, &next, vtype).map_err(|e| e.to_string())?;
                Ok((PathChange::Removed, dir))
            }
        }
    }
}

// ---- macOS / Linux ------------------------------------------------------

#[cfg(not(windows))]
mod platform {
    use super::*;
    use std::fs;

    fn link_dir() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".local").join("bin"))
    }

    fn dir_in_env_path(dir: &Path) -> bool {
        std::env::var_os("PATH")
            .map(|p| std::env::split_paths(&p).any(|e| e == dir))
            .unwrap_or(false)
    }

    /// True when `link` is a symbolic link to `binary`.
    fn links_to(link: &Path, binary: &Path) -> bool {
        fs::read_link(link).is_ok_and(|target| target == binary)
    }

    pub fn status() -> CliPathStatus {
        let binary = cli_binary();
        let dir = link_dir();
        let installed = match (&binary, &dir) {
            // Installed by a package next to other commands (/usr/bin).
            (Some(bin), _) if bin.parent().is_some_and(dir_in_env_path) => true,
            (Some(bin), Some(dir)) => links_to(&dir.join(CLI_BINARY_NAME), bin),
            _ => false,
        };
        let missing = dir.as_deref().is_some_and(|d| !dir_in_env_path(d));
        CliPathStatus {
            binary,
            installed,
            path_dir: dir,
            path_dir_missing_from_path: missing,
        }
    }

    pub fn install() -> Result<(PathChange, PathBuf), String> {
        let binary = cli_binary().ok_or_else(|| format!("{CLI_BINARY_NAME} not found next to this program."))?;
        let dir = link_dir().ok_or("Home folder not found.")?;
        let link = dir.join(CLI_BINARY_NAME);
        if links_to(&link, &binary) {
            return Ok((PathChange::AlreadyPresent, dir));
        }
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        match fs::symlink_metadata(&link) {
            Ok(meta) if meta.file_type().is_symlink() => {
                fs::remove_file(&link).map_err(|e| e.to_string())?;
            }
            Ok(_) => return Err(format!("{} already exists and is not a link.", link.display())),
            Err(_) => {}
        }
        std::os::unix::fs::symlink(&binary, &link).map_err(|e| e.to_string())?;
        Ok((PathChange::Added, dir))
    }

    pub fn uninstall() -> Result<(PathChange, PathBuf), String> {
        let dir = link_dir().ok_or("Home folder not found.")?;
        let link = dir.join(CLI_BINARY_NAME);
        match fs::symlink_metadata(&link) {
            // Only a link is ours to remove.
            Ok(meta) if meta.file_type().is_symlink() => {
                fs::remove_file(&link).map_err(|e| e.to_string())?;
                Ok((PathChange::Removed, dir))
            }
            _ => Ok((PathChange::NotPresent, dir)),
        }
    }
}

pub use platform::{install, status, uninstall};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_a_folder_once() {
        let dir = r"C:\Program Files\Claude Launcher";
        assert_eq!(
            path_with_dir_added(r"C:\a;C:\b", dir).as_deref(),
            Some(r"C:\a;C:\b;C:\Program Files\Claude Launcher")
        );
        assert_eq!(path_with_dir_added("", dir).as_deref(), Some(dir));
        assert_eq!(
            path_with_dir_added(r"C:\a;", dir).as_deref(),
            Some(r"C:\a;C:\Program Files\Claude Launcher")
        );
        // Same folder with another case or a trailing backslash: no change.
        assert_eq!(path_with_dir_added(r"C:\a;c:\program files\claude launcher\", dir), None);
    }

    #[test]
    fn removes_every_copy_of_a_folder() {
        let dir = r"C:\Tools\Launcher";
        assert_eq!(
            path_with_dir_removed(r"C:\a;C:\Tools\Launcher;C:\b;c:\tools\launcher\", dir).as_deref(),
            Some(r"C:\a;C:\b")
        );
        assert_eq!(path_with_dir_removed(r"C:\a;C:\b", dir), None);
        assert_eq!(path_with_dir_removed(dir, dir).as_deref(), Some(""));
    }

    #[test]
    fn strips_verbatim_prefix() {
        assert_eq!(
            strip_verbatim(PathBuf::from(r"\\?\C:\Apps\claude-launcher.exe")),
            PathBuf::from(r"C:\Apps\claude-launcher.exe")
        );
        assert_eq!(
            strip_verbatim(PathBuf::from(r"\\?\UNC\server\share")),
            PathBuf::from(r"\\?\UNC\server\share")
        );
    }
}
