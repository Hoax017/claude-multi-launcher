//! Puts the `claude-launcher` terminal command in the user's PATH, and takes
//! it out again. Used by the app's Settings, by `claude-launcher path ...`
//! and by the Windows installer hooks (`windows/hooks.nsh`).
//!
//! - Windows: the folder of `claude-launcher.exe` is added to the user PATH
//!   (`HKCU\Environment\Path`), then running programs are told about it.
//! - macOS / Linux: a symbolic link `~/.local/bin/claude-launcher` points at
//!   the binary (the folder the Claude Code installer also uses); an
//!   AppImage gets a copy instead. Linux packages (deb, rpm) already install
//!   the binary in `/usr/bin`. The app adds the link at launch unless the
//!   user removed it (`AppSettings::cli_command_opt_out`). When new
//!   terminals would not have `~/.local/bin` in their PATH, a marked line is
//!   added to `~/.zshrc` (or the bash startup file), and taken out again with
//!   the link.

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
    /// macOS/Linux: the link folder is missing from the user's PATH.
    pub path_dir_missing_from_path: bool,
    /// Linux packages (deb, rpm) install the command in /usr/bin themselves:
    /// nothing to add or remove.
    pub managed_by_system: bool,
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

// ---- Shell startup file (macOS / Linux) --------------------------------

/// First line of the block added to the shell startup file, used to find it.
pub const RC_MARKER: &str = "# Added by Claude Launcher: the claude-launcher command";
const RC_EXPORT: &str = "export PATH=\"$HOME/.local/bin:$PATH\"";

/// `content` with the PATH block appended, or `None` when it is already there.
pub fn rc_with_path_block(content: &str) -> Option<String> {
    if content.lines().any(|l| l.trim() == RC_MARKER) {
        return None;
    }
    let mut next = content.to_string();
    if !next.is_empty() && !next.ends_with('\n') {
        next.push('\n');
    }
    if !next.is_empty() {
        next.push('\n');
    }
    next.push_str(RC_MARKER);
    next.push('\n');
    next.push_str(RC_EXPORT);
    next.push('\n');
    Some(next)
}

/// `content` without the PATH block, or `None` when it was absent.
pub fn rc_without_path_block(content: &str) -> Option<String> {
    let lines: Vec<&str> = content.split_inclusive('\n').collect();
    let start = lines.iter().position(|l| l.trim() == RC_MARKER)?;
    let mut end = start + 1;
    if lines.get(end).is_some_and(|l| l.trim() == RC_EXPORT) {
        end += 1;
    }
    // The blank line written before the block goes too.
    let start = if start > 0 && lines[start - 1].trim().is_empty() { start - 1 } else { start };
    let mut next: String = lines[..start].concat();
    next.push_str(&lines[end..].concat());
    Some(next)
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
            managed_by_system: false,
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
    use std::process::{Command, Stdio};
    use std::time::Duration;

    fn link_dir() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".local").join("bin"))
    }

    /// Linux AppImage: the binary lives in a temporary mount, so a link to
    /// it would break once the app quits. The binary is copied instead.
    fn is_appimage() -> bool {
        cfg!(target_os = "linux") && std::env::var_os("APPIMAGE").is_some()
    }

    fn env_path_contains(dir: &Path) -> bool {
        std::env::var_os("PATH")
            .map(|p| std::env::split_paths(&p).any(|e| e == dir))
            .unwrap_or(false)
    }

    /// PATH of the user's interactive login shell. An app started from the
    /// Finder or some desktop launchers only gets a minimal PATH, which says
    /// nothing about what a new terminal will see. Bounded to 3 seconds in
    /// case a shell startup file waits for input.
    fn shell_path() -> Option<String> {
        const MARKER: &str = "__CML_PATH__";
        let shell = std::env::var("SHELL")
            .ok()
            .filter(|s| s.starts_with('/'))
            .unwrap_or_else(|| {
                if cfg!(target_os = "macos") { "/bin/zsh" } else { "/bin/sh" }.into()
            });
        let mut child = Command::new(shell)
            .args(["-ilc", &format!("printf '\\n{MARKER}%s\\n' \"$PATH\"")])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut stdout = child.stdout.take()?;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut out = String::new();
            let _ = std::io::Read::read_to_string(&mut stdout, &mut out);
            let _ = tx.send(out);
        });
        let out = rx.recv_timeout(Duration::from_secs(3)).ok();
        let _ = child.kill();
        let _ = child.wait();
        out?.lines()
            .find_map(|l| l.strip_prefix(MARKER).map(str::to_owned))
    }

    /// True when a new terminal of the user would have `dir` in its PATH.
    fn in_user_path(dir: &Path) -> bool {
        env_path_contains(dir)
            || shell_path().is_some_and(|p| std::env::split_paths(&p).any(|e| e == dir))
    }

    /// Startup file of the user's shell, read by new terminals: zsh and bash
    /// only (other shells get the hint shown by Settings and the command).
    fn shell_rc() -> Option<PathBuf> {
        let shell = std::env::var("SHELL").unwrap_or_default();
        let mut name = shell.rsplit('/').next().unwrap_or_default();
        // An app started from the Finder may have no SHELL: zsh is macOS's default.
        if name.is_empty() && cfg!(target_os = "macos") {
            name = "zsh";
        }
        let home = dirs::home_dir()?;
        match name {
            "zsh" => {
                let dir = std::env::var_os("ZDOTDIR").map(PathBuf::from).unwrap_or(home);
                Some(dir.join(".zshrc"))
            }
            "bash" if cfg!(target_os = "macos") => Some(home.join(".bash_profile")),
            "bash" => Some(home.join(".bashrc")),
            _ => None,
        }
    }

    /// Adds `~/.local/bin` to the PATH in the shell startup file when new
    /// terminals would not have it.
    fn ensure_dir_in_shell_path(dir: &Path) {
        if in_user_path(dir) {
            return;
        }
        let Some(rc) = shell_rc() else { return };
        let content = fs::read_to_string(&rc).unwrap_or_default();
        if let Some(next) = rc_with_path_block(&content) {
            let _ = fs::write(&rc, next);
        }
    }

    /// Takes out the block added by `ensure_dir_in_shell_path`, if any.
    fn remove_dir_from_shell_path() {
        let Some(rc) = shell_rc() else { return };
        let Ok(content) = fs::read_to_string(&rc) else { return };
        if let Some(next) = rc_without_path_block(&content) {
            let _ = fs::write(&rc, next);
        }
    }

    /// True when `link` is a symbolic link to `binary`.
    fn links_to(link: &Path, binary: &Path) -> bool {
        fs::read_link(link).is_ok_and(|target| target == binary)
    }

    fn is_regular_file(path: &Path) -> bool {
        fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_file())
    }

    pub fn status() -> CliPathStatus {
        let binary = cli_binary();
        let dir = link_dir();
        let bin_dir = binary.as_deref().and_then(Path::parent);
        // Installed by a package next to other commands (/usr/bin): the
        // package manager owns it, there is nothing to add or remove.
        let managed = match (bin_dir, &dir) {
            (Some(b), Some(d)) if b == d.as_path() => false,
            (Some(b), _) => env_path_contains(b),
            _ => false,
        };
        let installed = managed
            || match (&binary, &dir) {
                (Some(bin), Some(dir)) => {
                    let target = dir.join(CLI_BINARY_NAME);
                    links_to(&target, bin) || (is_regular_file(&target) && is_appimage())
                        || bin_dir == Some(dir.as_path())
                }
                _ => false,
            };
        let missing = !managed && installed && dir.as_deref().is_some_and(|d| !in_user_path(d));
        let path_dir = if managed { bin_dir.map(Path::to_path_buf) } else { dir };
        CliPathStatus {
            binary,
            installed,
            path_dir,
            path_dir_missing_from_path: missing,
            managed_by_system: managed,
        }
    }

    pub fn install() -> Result<(PathChange, PathBuf), String> {
        let current = status();
        if current.managed_by_system {
            return Ok((PathChange::AlreadyPresent, current.path_dir.unwrap_or_default()));
        }
        let binary = cli_binary().ok_or_else(|| format!("{CLI_BINARY_NAME} not found next to this program."))?;
        let dir = link_dir().ok_or("Home folder not found.")?;
        let target = dir.join(CLI_BINARY_NAME);
        if binary == target || (!is_appimage() && links_to(&target, &binary)) {
            ensure_dir_in_shell_path(&dir);
            return Ok((PathChange::AlreadyPresent, dir));
        }
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        match fs::symlink_metadata(&target) {
            Ok(meta) if meta.file_type().is_symlink() => {
                fs::remove_file(&target).map_err(|e| e.to_string())?;
            }
            // An AppImage copy from an earlier version: refreshed below.
            Ok(meta) if meta.file_type().is_file() && is_appimage() => {}
            Ok(_) => return Err(format!("{} already exists and is not a link.", target.display())),
            Err(_) => {}
        }
        if is_appimage() {
            use std::os::unix::fs::PermissionsExt;
            fs::copy(&binary, &target).map_err(|e| e.to_string())?;
            fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
        } else {
            std::os::unix::fs::symlink(&binary, &target).map_err(|e| e.to_string())?;
        }
        ensure_dir_in_shell_path(&dir);
        Ok((PathChange::Added, dir))
    }

    /// True when this program runs from where it is installed for good: a
    /// `.app` bundle outside a mounted disk image or App Translocation on
    /// macOS, an AppImage on Linux. Not a dev build (`target/debug`), whose
    /// link would replace the installed command (nor a bundle built
    /// there). deb and rpm packages
    /// install the command themselves.
    fn installed_for_good() -> bool {
        if is_appimage() {
            return true;
        }
        if !cfg!(target_os = "macos") {
            return false;
        }
        let Some(exe) = std::env::current_exe().ok().and_then(|e| e.canonicalize().ok()) else {
            return false;
        };
        let text = exe.to_string_lossy();
        text.contains(".app/Contents/MacOS/")
            && !text.starts_with("/Volumes/")
            && !text.contains("/AppTranslocation/")
            && !text.contains("/target/")
    }

    pub fn auto_install() -> Option<PathChange> {
        if !installed_for_good() {
            return None;
        }
        // Already in place: skip `install`, whose status check starts the
        // user's login shell.
        if let (Some(binary), Some(dir)) = (cli_binary(), link_dir()) {
            if !is_appimage() && links_to(&dir.join(CLI_BINARY_NAME), &binary) {
                return Some(PathChange::AlreadyPresent);
            }
        }
        install().ok().map(|(change, _)| change)
    }

    pub fn uninstall() -> Result<(PathChange, PathBuf), String> {
        let dir = link_dir().ok_or("Home folder not found.")?;
        let target = dir.join(CLI_BINARY_NAME);
        let current = std::env::current_exe().ok().and_then(|e| e.canonicalize().ok());
        let ours = match fs::symlink_metadata(&target) {
            Ok(meta) if meta.file_type().is_symlink() => true,
            // A copy made for an AppImage, or the copy running this command.
            Ok(meta) if meta.file_type().is_file() => {
                is_appimage() || current.as_deref() == Some(target.as_path())
            }
            _ => false,
        };
        if !ours {
            return Ok((PathChange::NotPresent, dir));
        }
        fs::remove_file(&target).map_err(|e| e.to_string())?;
        remove_dir_from_shell_path();
        Ok((PathChange::Removed, dir))
    }
}

#[cfg(windows)]
mod auto {
    /// The Windows installer adds the command itself (`windows/hooks.nsh`).
    pub fn auto_install() -> Option<super::PathChange> {
        None
    }
}
#[cfg(not(windows))]
use platform as auto;

/// Called at app launch: puts the terminal command in place (or points the
/// link at the current app after a move or an update) when the app is
/// installed for good. Linux packages and Windows installers do it
/// themselves. Returns `None` when nothing was tried.
pub use auto::auto_install;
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
    fn adds_the_rc_block_once() {
        let added = rc_with_path_block("alias ll='ls -l'").unwrap();
        assert_eq!(
            added,
            format!("alias ll='ls -l'\n\n{RC_MARKER}\n{RC_EXPORT}\n")
        );
        assert_eq!(rc_with_path_block(&added), None);
        assert_eq!(rc_with_path_block("").unwrap(), format!("{RC_MARKER}\n{RC_EXPORT}\n"));
    }

    #[test]
    fn removes_the_rc_block_and_keeps_the_rest() {
        let original = "export A=1\n";
        let added = rc_with_path_block(original).unwrap();
        assert_eq!(rc_without_path_block(&added).as_deref(), Some(original));
        let middle = format!("a\n{RC_MARKER}\n{RC_EXPORT}\nb\n");
        assert_eq!(rc_without_path_block(&middle).as_deref(), Some("a\nb\n"));
        assert_eq!(rc_without_path_block("export PATH=\"$HOME/.local/bin:$PATH\"\n"), None);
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
