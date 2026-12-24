//! Detects running Claude Desktop and Claude Code CLI instances of each
//! profile by scanning the OS process list, so statuses survive a restart of
//! the launcher and include instances it did not start itself.

use std::path::{Path, PathBuf};

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// Marker placed in the command line of the terminal opened for a profile's CLI.
pub fn cli_marker(profile_id: &str) -> String {
    format!("Claude Code - {profile_id}")
}

/// Environment variable that marks the Claude Code CLI process of a profile
/// outside Windows (its value is the profile id).
pub const CLI_PROFILE_ENV: &str = "CML_PROFILE_ID";

struct ProcInfo {
    pid: u32,
    name: String,
    cmd: String,
    /// Executable the process runs from.
    exe: Option<PathBuf>,
    /// `CML_PROFILE_ID` value from the process environment (outside Windows).
    #[cfg_attr(windows, allow(dead_code))]
    cli_profile: Option<String>,
}

/// Snapshot of running processes with their command lines (lowercased).
pub struct ProcessScan {
    procs: Vec<ProcInfo>,
}

fn normalize(s: &str) -> String {
    s.replace('/', "\\").replace('"', "").to_lowercase()
}

impl ProcessScan {
    pub fn take() -> Self {
        let Ok(mut sys) = System::new() else {
            return Self { procs: Vec::new() };
        };
        let kind = ProcessRefreshKind::nothing()
            .with_cmd(UpdateKind::Always)
            .with_exe(UpdateKind::Always);
        // Outside Windows the CLI is found through its environment.
        #[cfg(not(windows))]
        let kind = kind.with_environ(UpdateKind::Always);
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
        let procs = sys
            .processes()
            .values()
            .map(|p| ProcInfo {
                pid: p.pid().as_u32(),
                name: p.name().to_string_lossy().to_lowercase(),
                cmd: normalize(
                    &p.cmd()
                        .iter()
                        .map(|a| a.to_string_lossy())
                        .collect::<Vec<_>>()
                        .join(" "),
                ),
                exe: p.exe().map(Path::to_path_buf),
                cli_profile: cli_profile_of(p),
            })
            .collect();
        Self { procs }
    }

    /// Main Claude Desktop process running on `user_data_dir`, if any.
    pub fn desktop_pid(&self, user_data_dir: &Path) -> Option<u32> {
        self.desktop_proc(user_data_dir).map(|p| p.pid)
    }

    /// Main Claude Desktop process of the default installation: `executable`
    /// run without its own `--user-data-dir`.
    pub fn default_desktop_pid(&self, executable: &Path) -> Option<u32> {
        self.procs
            .iter()
            .filter(|p| p.exe.as_deref() == Some(executable))
            .find(|p| !p.cmd.contains("--type=") && !p.cmd.contains("--user-data-dir"))
            .map(|p| p.pid)
    }

    /// Executable the profile's main Claude Desktop process runs from.
    pub fn desktop_exe(&self, user_data_dir: &Path) -> Option<PathBuf> {
        self.desktop_proc(user_data_dir).and_then(|p| p.exe.clone())
    }

    fn desktop_proc(&self, user_data_dir: &Path) -> Option<&ProcInfo> {
        let needle = format!("--user-data-dir={}", normalize(&user_data_dir.to_string_lossy()));
        let needle = needle.trim_end_matches('\\').to_string();
        self.procs
            .iter()
            .filter(|p| p.name.starts_with("claude") && !p.cmd.contains("--type="))
            .find(|p| {
                p.cmd
                    .find(&needle)
                    .map(|i| {
                        // The path must end right after the needle (no longer sibling path).
                        let rest = &p.cmd[i + needle.len()..];
                        rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\\')
                    })
                    .unwrap_or(false)
            })
    }

    /// Pids of the processes running from inside `dir` (an app bundle), the
    /// Squirrel installer excluded (it lives in the bundle and does the update).
    pub fn pids_under(&self, dir: &Path) -> Vec<u32> {
        self.procs
            .iter()
            .filter(|p| !p.name.contains("shipit"))
            .filter(|p| p.exe.as_deref().is_some_and(|e| e.starts_with(dir)))
            .map(|p| p.pid)
            .collect()
    }

    /// Terminal process hosting the profile's Claude Code CLI, if any.
    #[cfg(windows)]
    pub fn cli_pid(&self, profile_id: &str) -> Option<u32> {
        let needle = format!("{} &&", cli_marker(profile_id)).to_lowercase();
        self.procs
            .iter()
            .find(|p| p.name == "cmd.exe" && p.cmd.contains(&needle))
            .map(|p| p.pid)
    }

    /// Claude Code CLI process of the profile, if any. The CLI is started with
    /// `CML_PROFILE_ID=<id>`; its children (tools, MCP servers) inherit it, so
    /// a process named `claude*` is preferred (a native install may instead be
    /// named after its version, hence the fallback to any marked process).
    #[cfg(not(windows))]
    pub fn cli_pid(&self, profile_id: &str) -> Option<u32> {
        let marked: Vec<&ProcInfo> = self
            .procs
            .iter()
            .filter(|p| p.cli_profile.as_deref() == Some(profile_id))
            .collect();
        marked
            .iter()
            .find(|p| p.name.starts_with("claude"))
            .or_else(|| marked.first())
            .map(|p| p.pid)
    }
}

#[cfg(windows)]
fn cli_profile_of(_p: &sysinfo::Process) -> Option<String> {
    None
}

#[cfg(not(windows))]
fn cli_profile_of(p: &sysinfo::Process) -> Option<String> {
    let prefix = format!("{CLI_PROFILE_ENV}=");
    p.environ().iter().find_map(|e| {
        e.to_string_lossy()
            .strip_prefix(&prefix)
            .map(str::to_owned)
    })
}

