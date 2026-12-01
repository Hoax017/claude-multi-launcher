//! Finds and closes the Claude instance that holds a data folder open.
//!
//! Uses the Windows Restart Manager to list the exact processes locking the
//! folder's session files, climbs to the root `claude` process of that tree,
//! and terminates the whole tree. Only processes whose executable name
//! contains "claude" are ever touched, and never the launcher itself.

use std::path::Path;
#[cfg(windows)]
use std::path::PathBuf;

/// Files Electron keeps open while Claude runs on a data folder.
#[cfg(windows)]
fn lock_candidates(folder: &Path) -> Vec<PathBuf> {
    [
        folder.join("lockfile"),
        folder.join("Network").join("Cookies"),
        folder.join("Cookies"),
    ]
    .into_iter()
    .filter(|p| p.is_file())
    .collect()
}

/// Closes every Claude process tree that locks `folder`. Returns the number of trees closed.
pub fn close_claude_using_folder(folder: &Path) -> Result<usize, String> {
    imp::close_claude_using_folder(folder)
}

#[cfg(windows)]
mod imp {
    use super::lock_candidates;
    use std::collections::{HashMap, HashSet};
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::Command;

    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_MORE_DATA, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::RestartManager::{
        RmEndSession, RmGetList, RmRegisterResources, RmStartSession, CCH_RM_SESSION_KEY,
        RM_PROCESS_INFO,
    };

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    struct ProcEntry {
        parent: u32,
        exe: String,
    }

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    /// PIDs of processes holding any of the given files open.
    fn locking_pids(files: &[std::path::PathBuf]) -> Result<Vec<u32>, String> {
        if files.is_empty() {
            return Ok(Vec::new());
        }
        let wide_files: Vec<Vec<u16>> = files.iter().map(|f| wide(f)).collect();
        let ptrs: Vec<*const u16> = wide_files.iter().map(|w| w.as_ptr()).collect();

        unsafe {
            let mut session = 0u32;
            let mut key = [0u16; CCH_RM_SESSION_KEY as usize + 1];
            let rc = RmStartSession(&mut session, 0, key.as_mut_ptr());
            if rc != 0 {
                return Err(format!("RmStartSession a échoué (code {rc})."));
            }

            let result = (|| {
                let rc = RmRegisterResources(
                    session,
                    ptrs.len() as u32,
                    ptrs.as_ptr(),
                    0,
                    std::ptr::null(),
                    0,
                    std::ptr::null(),
                );
                if rc != 0 {
                    return Err(format!("RmRegisterResources a échoué (code {rc})."));
                }

                let mut needed = 0u32;
                let mut count = 0u32;
                let mut reasons = 0u32;
                let mut infos: Vec<RM_PROCESS_INFO> = Vec::new();
                for _ in 0..3 {
                    count = infos.len() as u32;
                    let rc = RmGetList(
                        session,
                        &mut needed,
                        &mut count,
                        if infos.is_empty() { std::ptr::null_mut() } else { infos.as_mut_ptr() },
                        &mut reasons,
                    );
                    if rc == 0 {
                        break;
                    }
                    if rc != ERROR_MORE_DATA {
                        return Err(format!("RmGetList a échoué (code {rc})."));
                    }
                    infos = vec![std::mem::zeroed(); needed as usize];
                }
                Ok(infos
                    .iter()
                    .take(count as usize)
                    .map(|i| i.Process.dwProcessId)
                    .collect())
            })();

            RmEndSession(session);
            result
        }
    }

    fn process_table() -> HashMap<u32, ProcEntry> {
        let mut table = HashMap::new();
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE || snap.is_null() {
                return table;
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
                    table.insert(
                        entry.th32ProcessID,
                        ProcEntry {
                            parent: entry.th32ParentProcessID,
                            exe: String::from_utf16_lossy(&entry.szExeFile[..len]),
                        },
                    );
                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
        table
    }

    fn is_claude(entry: &ProcEntry) -> bool {
        entry.exe.to_ascii_lowercase().contains("claude")
            && !entry.exe.to_ascii_lowercase().contains("launcher")
    }

    /// Climbs parents while they are still Claude processes.
    fn root_of(pid: u32, table: &HashMap<u32, ProcEntry>) -> u32 {
        let mut current = pid;
        let mut seen = HashSet::new();
        while seen.insert(current) {
            let Some(entry) = table.get(&current) else { break };
            match table.get(&entry.parent) {
                Some(parent) if is_claude(parent) && entry.parent != current => {
                    current = entry.parent
                }
                _ => break,
            }
        }
        current
    }

    pub fn close_claude_using_folder(folder: &Path) -> Result<usize, String> {
        let pids = locking_pids(&lock_candidates(folder))?;
        if pids.is_empty() {
            return Ok(0);
        }
        let table = process_table();
        let own_pid = std::process::id();

        let roots: HashSet<u32> = pids
            .into_iter()
            .filter(|pid| *pid != own_pid && table.get(pid).is_some_and(is_claude))
            .map(|pid| root_of(pid, &table))
            .filter(|root| *root != own_pid)
            .collect();

        if roots.is_empty() {
            return Err(
                "Le dossier est verrouillé par un programme qui n'est pas Claude : fermez-le manuellement."
                    .into(),
            );
        }

        for root in &roots {
            let status = Command::new("taskkill")
                .args(["/PID", &root.to_string(), "/T", "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .status()
                .map_err(|e| format!("Impossible de lancer taskkill : {e}"))?;
            if !status.success() {
                return Err(format!("taskkill a échoué pour le processus {root}."));
            }
        }
        Ok(roots.len())
    }
}

/// Unix: the Chromium `SingletonLock` symlink names the main process of the
/// instance running on the folder; SIGTERM lets it quit cleanly (its helper
/// processes follow).
#[cfg(unix)]
mod imp {
    use std::path::Path;

    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

    pub fn close_claude_using_folder(folder: &Path) -> Result<usize, String> {
        let Some(pid) = crate::import_check::singleton_lock_pid(folder) else {
            return Ok(0);
        };
        if !crate::launcher::is_pid_alive(pid) {
            return Ok(0);
        }
        if pid == std::process::id() {
            return Err("Le dossier est utilisé par le lanceur lui-même.".into());
        }

        let mut sys = System::new().map_err(|e| e.to_string())?;
        let target = Pid::from_u32(pid);
        sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[target]),
            true,
            ProcessRefreshKind::nothing(),
        );
        let name = sys
            .process(target)
            .map(|p| p.name().to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !name.contains("claude") || name.contains("launcher") {
            return Err(
                "Le dossier est verrouillé par un programme qui n'est pas Claude : fermez-le manuellement."
                    .into(),
            );
        }

        let pid_t = libc::pid_t::try_from(pid).map_err(|e| e.to_string())?;
        if unsafe { libc::kill(pid_t, libc::SIGTERM) } != 0 {
            return Err(format!(
                "Impossible d'arrêter le processus {pid} : {}",
                std::io::Error::last_os_error()
            ));
        }
        // Give Claude time to quit so the caller's re-check sees a free folder.
        for _ in 0..50 {
            if !crate::launcher::is_pid_alive(pid) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        Ok(1)
    }
}
