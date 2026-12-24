//! The default Claude installation, shown next to the profiles: it can be
//! opened, stopped and used as a copy source, never edited or deleted.

use std::process::{Command, Stdio};
use std::sync::{LazyLock, Mutex};

use serde::Serialize;

use crate::account::{AccountCache, AccountInfo};
use crate::conversations::{SessionSource, DEFAULT_SOURCE_ID};
use crate::launcher::{focus_window_by_pid, terminate_pid, ProcessTracker};
use crate::process_scan::ProcessScan;
use crate::profiles::AppSettings;
use crate::usage::{read_plan_usage, PlanUsage};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefaultInstall {
    /// Set while the default Claude Desktop runs.
    pub pid: Option<u32>,
    /// A CLI opened from the default card is running.
    pub cli_running: bool,
    pub desktop_account: Option<AccountInfo>,
    pub usage: Option<PlanUsage>,
}

fn desktop_pid(scan: &ProcessScan, settings: &AppSettings) -> Option<u32> {
    let executable = ProcessTracker::resolve_executable(settings).ok()?;
    scan.default_desktop_pid(&executable)
}

/// The card is polled: the account is read again only when its files change.
static ACCOUNTS: LazyLock<Mutex<AccountCache>> = LazyLock::new(Default::default);

/// `None` when this machine has no default installation data.
pub fn info(settings: &AppSettings) -> Option<DefaultInstall> {
    let source = SessionSource::default_install()?;
    if !source.user_data_dir.is_dir() && !source.claude_config_dir.is_dir() {
        return None;
    }
    let scan = ProcessScan::take();
    Some(DefaultInstall {
        pid: desktop_pid(&scan, settings),
        cli_running: scan.cli_pid(DEFAULT_SOURCE_ID).is_some(),
        desktop_account: ACCOUNTS
            .lock()
            .ok()
            .and_then(|mut cache| cache.desktop(&source.user_data_dir)),
        usage: read_plan_usage(&source.user_data_dir),
    })
}

/// Quits the default Claude Desktop, if it runs.
pub fn stop(settings: &AppSettings) -> Result<(), String> {
    match desktop_pid(&ProcessScan::take(), settings) {
        Some(pid) => terminate_pid(pid).map_err(|e| e.to_string()),
        None => Ok(()),
    }
}

/// Starts the default Claude Desktop, or brings it to the front.
pub fn launch(settings: &AppSettings) -> Result<(), String> {
    let executable = ProcessTracker::resolve_executable(settings).map_err(|e| e.to_string())?;
    if let Some(pid) = ProcessScan::take().default_desktop_pid(&executable) {
        let _ = focus_window_by_pid(pid);
        return Ok(());
    }

    // macOS: `-n` because a profile instance may run from the same bundle.
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let bundle = executable
            .ancestors()
            .find(|p| p.extension().is_some_and(|e| e == "app"));
        match bundle {
            Some(bundle) => {
                let mut cmd = Command::new("/usr/bin/open");
                cmd.arg("-n").arg("-a").arg(bundle);
                cmd
            }
            None => Command::new(&executable),
        }
    };
    #[cfg(not(target_os = "macos"))]
    let mut cmd = Command::new(&executable);

    crate::launcher::strip_inherited_claude_env(&mut cmd);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
