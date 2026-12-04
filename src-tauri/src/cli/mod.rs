//! The `claude-launcher` terminal command (`src/bin/claude-launcher.rs`):
//! starts Claude Code (CLI) with a profile in the current terminal, lists
//! profiles, and offers an interactive menu (see `tui`). It shares the app's
//! profile store and launch logic and never starts the app itself, so it
//! does not touch the app's single-instance lock.

pub mod args;
pub(crate) mod bars;
pub mod resolve;
pub(crate) mod theme;
mod tui;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};

use crate::cli_path::{self, PathChange};
use crate::i18n::{cli_strings, CliStrings};
use crate::launcher::{self, ProcessTracker};
use crate::profiles::{Profile, ProfileStatus, ProfileStore};
use crate::sync::sync_target_profile_if_configured;
use args::{parse_args, ArgError, CliCommand, PathAction};
use resolve::{resolve_profile, Resolution};

/// Exit code of a usage error.
const EXIT_USAGE: i32 = 2;
/// Exit code of any other failure.
const EXIT_FAILURE: i32 = 1;

/// Runs the command with the process arguments; returns the exit code.
pub fn main() -> i32 {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    run(args)
}

fn fill(template: &str, pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .fold(template.to_string(), |s, (k, v)| s.replace(&format!("{{{k}}}"), v))
}

fn load_store() -> Result<ProfileStore, String> {
    ProfileStore::load_default().map_err(|e| e.to_string())
}

/// Language of the app settings, English when the store cannot be read.
fn strings_for(store: Option<&ProfileStore>) -> &'static CliStrings {
    cli_strings(store.map(|s| s.settings().language.as_str()).unwrap_or(""))
}

pub fn run(args: Vec<String>) -> i32 {
    let store = load_store();
    let s = strings_for(store.as_ref().ok());

    // `--theme` and `--bars` apply for this run only; the menu's `t` and `b`
    // keys save the choice in the settings.
    let (args, theme_arg) = theme::take_option(args, "--theme");
    let (args, bars_arg) = theme::take_option(args, "--bars");
    let settings = store.as_ref().ok().map(|st| st.settings());
    let theme = match theme_arg {
        Some(name) => match theme::find(&name) {
            Some(i) => i,
            None => {
                eprintln!("{}", fill(s.unknown_theme, &[("arg", &name), ("names", &theme::names(s))]));
                return EXIT_USAGE;
            }
        },
        None => theme::from_settings(settings.and_then(|st| st.cli_theme.as_deref())),
    };
    let bar_style = match bars_arg {
        Some(name) => match bars::find(&name) {
            Some(i) => i,
            None => {
                eprintln!("{}", fill(s.unknown_bars, &[("arg", &name), ("names", &bars::names(s))]));
                return EXIT_USAGE;
            }
        },
        None => bars::from_settings(settings.and_then(|st| st.cli_bars.as_deref())),
    };

    let command = match parse_args(args) {
        Ok(c) => c,
        Err(err) => {
            let msg = match &err {
                ArgError::MissingProfileName => s.missing_profile_name.to_string(),
                ArgError::UnknownCommand(a) => fill(s.unknown_command, &[("arg", a)]),
                ArgError::UnknownOption(a) => fill(s.unknown_option, &[("arg", a)]),
                ArgError::UnexpectedArgument(a) => fill(s.unexpected_argument, &[("arg", a)]),
            };
            eprintln!("{msg}");
            eprintln!("{}", s.see_help);
            return EXIT_USAGE;
        }
    };

    match command {
        CliCommand::Help => {
            println!("claude-launcher {}\n\n{}", env!("CARGO_PKG_VERSION"), s.help);
            0
        }
        CliCommand::Version => {
            println!("claude-launcher {}", env!("CARGO_PKG_VERSION"));
            0
        }
        CliCommand::Path(action) => run_path(action, s),
        other => {
            let mut store = match store {
                Ok(store) => store,
                Err(e) => {
                    eprintln!("{}", fill(s.load_failed, &[("error", &e)]));
                    return EXIT_FAILURE;
                }
            };
            match other {
                CliCommand::List { json } => run_list(&store, json, s),
                CliCommand::Start {
                    profile,
                    claude_args,
                } => run_start(&mut store, &profile, &claude_args, s),
                CliCommand::Interactive => match tui::run(&mut store, s, theme, bar_style) {
                    Ok(Some(profile_id)) => launch(&mut store, &profile_id, &[], s),
                    Ok(None) => 0,
                    Err(e) => {
                        eprintln!("{e}");
                        EXIT_FAILURE
                    }
                },
                _ => unreachable!("handled above"),
            }
        }
    }
}

/// Profiles with their live status, accounts and usage (see
/// `ProcessTracker::apply_statuses`).
pub(crate) fn profiles_with_status(store: &ProfileStore) -> Vec<Profile> {
    let mut profiles = store.list_profiles().to_vec();
    ProcessTracker::new().apply_statuses(&mut profiles);
    profiles
}

/// "Desktop open · CLI open", or "closed".
pub(crate) fn status_text(p: &Profile, s: &CliStrings) -> String {
    let mut parts = Vec::new();
    if matches!(p.status, ProfileStatus::Running { .. }) {
        parts.push(s.status_desktop);
    }
    if p.cli_running {
        parts.push(s.status_cli);
    }
    if parts.is_empty() {
        s.status_closed.to_string()
    } else {
        parts.join(" · ")
    }
}

/// "5h 34% · 7d 12%", or empty when unknown.
pub(crate) fn usage_text(p: &Profile, s: &CliStrings) -> String {
    p.usage
        .map(|u| {
            format!(
                "{} {}% · {} {}%",
                s.five_hours, u.five_hour, s.seven_days, u.seven_day
            )
        })
        .unwrap_or_default()
}

/// `#RRGGBB` to RGB, `None` when malformed.
pub(crate) fn hex_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let digits = hex.trim().strip_prefix('#')?;
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some((channel(0)?, channel(2)?, channel(4)?))
}

/// Lets the Windows console interpret ANSI colors. True when colors can be used.
fn enable_ansi(stream_is_terminal: bool) -> bool {
    if !stream_is_terminal || std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Console::{
            GetConsoleMode, GetStdHandle, SetConsoleMode, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
            STD_OUTPUT_HANDLE,
        };
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0u32;
        if GetConsoleMode(handle, &mut mode) == 0 {
            return false;
        }
        if mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING == 0
            && SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) == 0
        {
            return false;
        }
    }
    true
}

fn colored_dot(hex: &str, color: bool) -> String {
    match (color, hex_rgb(hex)) {
        (true, Some((r, g, b))) => format!("\x1b[38;2;{r};{g};{b}m●\x1b[0m"),
        _ => "●".to_string(),
    }
}

fn pad(text: &str, width: usize) -> String {
    let len = text.chars().count();
    format!("{text}{}", " ".repeat(width.saturating_sub(len)))
}

/// Writes the profile table (`list`, and after a "not found" error).
fn write_profile_table(out: &mut dyn Write, profiles: &[Profile], s: &CliStrings, color: bool) {
    let name_w = profiles.iter().map(|p| p.name.chars().count()).max().unwrap_or(0);
    let id_w = profiles.iter().map(|p| p.id.chars().count() + 2).max().unwrap_or(0);
    let status_w = profiles
        .iter()
        .map(|p| status_text(p, s).chars().count())
        .max()
        .unwrap_or(0);
    for p in profiles {
        let line = format!(
            "  {} {}  {}  {}  {}",
            colored_dot(&p.badge_color, color),
            pad(&p.name, name_w),
            pad(&format!("({})", p.id), id_w),
            pad(&status_text(p, s), status_w),
            usage_text(p, s),
        );
        let _ = writeln!(out, "{}", line.trim_end());
    }
}

fn run_list(store: &ProfileStore, json: bool, s: &CliStrings) -> i32 {
    let profiles = profiles_with_status(store);
    if json {
        let items: Vec<serde_json::Value> = profiles
            .iter()
            .map(|p| {
                serde_json::json!({
                    "id": p.id,
                    "name": p.name,
                    "badgeColor": p.badge_color,
                    "desktopRunning": matches!(p.status, ProfileStatus::Running { .. }),
                    "cliRunning": p.cli_running,
                    "usage": p.usage,
                    "cliAccount": p.cli_account.as_ref().map(|a| &a.email),
                    "claudeConfigDir": p.claude_config_dir,
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&items).unwrap_or_else(|_| "[]".into())
        );
        return 0;
    }
    if profiles.is_empty() {
        println!("{}", s.no_profiles);
        return 0;
    }
    let color = enable_ansi(std::io::stdout().is_terminal());
    write_profile_table(&mut std::io::stdout(), &profiles, s, color);
    0
}

fn run_start(store: &mut ProfileStore, query: &str, claude_args: &[String], s: &CliStrings) -> i32 {
    let profiles = store.list_profiles().to_vec();
    let id = match resolve_profile(&profiles, query) {
        Resolution::Found(p) => p.id.clone(),
        Resolution::Ambiguous(matches) => {
            eprintln!("{}", fill(s.ambiguous_profile, &[("name", query)]));
            let ids: Vec<&str> = matches.iter().map(|p| p.id.as_str()).collect();
            let matches: Vec<Profile> = profiles_with_status(store)
                .into_iter()
                .filter(|p| ids.contains(&p.id.as_str()))
                .collect();
            let color = enable_ansi(std::io::stderr().is_terminal());
            write_profile_table(&mut std::io::stderr(), &matches, s, color);
            return EXIT_FAILURE;
        }
        Resolution::NotFound => {
            eprintln!("{}", fill(s.profile_not_found, &[("name", query)]));
            if profiles.is_empty() {
                eprintln!("{}", s.no_profiles);
            } else {
                eprintln!("{}", s.available_profiles);
                let color = enable_ansi(std::io::stderr().is_terminal());
                write_profile_table(&mut std::io::stderr(), &profiles_with_status(store), s, color);
            }
            return EXIT_FAILURE;
        }
    };
    launch(store, &id, claude_args, s)
}

/// Starts Claude Code for a profile in the current folder and terminal, as
/// the app does: master-profile sync first, folder remembered in the
/// profile's recent CLI folders.
fn launch(store: &mut ProfileStore, profile_id: &str, claude_args: &[String], s: &CliStrings) -> i32 {
    let Some(profile) = store.get_profile(profile_id).cloned() else {
        eprintln!("{}", fill(s.profile_not_found, &[("name", profile_id)]));
        return EXIT_FAILURE;
    };
    if launcher::find_claude_cli().is_none() {
        eprintln!("{}", s.cli_not_found);
        return EXIT_FAILURE;
    }
    if let Err(e) = sync_target_profile_if_configured(store, &profile.id) {
        eprintln!("{}", fill(s.sync_failed, &[("error", &e.to_string())]));
        return EXIT_FAILURE;
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    // Best effort: a failure here must not prevent the launch. Reload first
    // so changes saved by the app meanwhile are kept.
    store.reload_if_changed();
    let _ = store.record_cli_dir(&profile.id, &cwd);

    let color = enable_ansi(std::io::stderr().is_terminal());
    eprintln!(
        "{} {}",
        colored_dot(&profile.badge_color, color),
        fill(
            s.starting,
            &[("name", &profile.name), ("dir", &cwd.display().to_string())]
        )
    );
    let args: Vec<OsString> = claude_args.iter().map(OsString::from).collect();
    match launcher::run_cli_in_terminal(&profile, &cwd, &args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{}", fill(s.launch_failed, &[("error", &e)]));
            EXIT_FAILURE
        }
    }
}

fn run_path(action: PathAction, s: &CliStrings) -> i32 {
    let dir_text = |d: &Path| d.display().to_string();
    let result = match action {
        PathAction::Status => {
            let status = cli_path::status();
            let dir = status.path_dir.as_deref().map(dir_text).unwrap_or_default();
            if status.installed {
                println!("{}", fill(s.path_status_on, &[("dir", &dir)]));
            } else {
                println!("{}", s.path_status_off);
            }
            return 0;
        }
        PathAction::Install => cli_path::install(),
        PathAction::Uninstall => cli_path::uninstall(),
    };
    if result.is_ok() {
        // Removed by hand: the app must not add it back at its next launch.
        if let Ok(mut store) = load_store() {
            let _ = store.set_cli_command_opt_out(matches!(action, PathAction::Uninstall));
        }
    }
    match result {
        Ok((change, dir)) => {
            let dir = dir_text(&dir);
            let msg = match change {
                PathChange::Added => s.path_added,
                PathChange::AlreadyPresent => s.path_already,
                PathChange::Removed => s.path_removed,
                PathChange::NotPresent => s.path_not_present,
            };
            println!("{}", fill(msg, &[("dir", &dir)]));
            if matches!(change, PathChange::Added | PathChange::AlreadyPresent)
                && cli_path::status().path_dir_missing_from_path
            {
                println!("{}", fill(s.path_hint_local_bin, &[("dir", &dir)]));
            }
            0
        }
        Err(e) => {
            eprintln!("{e}");
            EXIT_FAILURE
        }
    }
}

/// Parses the environment field of the creation form: `KEY=value` entries
/// separated by `;` or new lines. Returns the first malformed entry on error.
pub(crate) fn parse_env_field(raw: &str) -> Result<BTreeMap<String, String>, String> {
    let mut vars = BTreeMap::new();
    for entry in raw.split([';', '\n']) {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let (key, value) = entry.split_once('=').ok_or_else(|| entry.to_string())?;
        let key = key.trim();
        if key.is_empty() {
            return Err(entry.to_string());
        }
        vars.insert(key.to_string(), value.trim().to_string());
    }
    Ok(vars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_env_field() {
        let vars = parse_env_field(" A=1; B_2 = two words ;;\nC=x=y ").unwrap();
        assert_eq!(vars.get("A").map(String::as_str), Some("1"));
        assert_eq!(vars.get("B_2").map(String::as_str), Some("two words"));
        assert_eq!(vars.get("C").map(String::as_str), Some("x=y"));
        assert!(parse_env_field("").unwrap().is_empty());
        assert_eq!(parse_env_field("A=1; oops"), Err("oops".into()));
        assert_eq!(parse_env_field("=1"), Err("=1".into()));
    }

    #[test]
    fn reads_hex_colors() {
        assert_eq!(hex_rgb("#D97757"), Some((0xD9, 0x77, 0x57)));
        assert_eq!(hex_rgb("#fff"), None);
        assert_eq!(hex_rgb("D97757"), None);
        assert_eq!(hex_rgb("#ZZ7757"), None);
    }

    #[test]
    fn fills_placeholders() {
        assert_eq!(
            fill("Profile {name} in {dir}", &[("name", "A"), ("dir", "B")]),
            "Profile A in B"
        );
    }

    #[test]
    fn usage_errors_exit_with_code_2() {
        assert_eq!(run(vec!["start".into()]), EXIT_USAGE);
        assert_eq!(run(vec!["bogus".into()]), EXIT_USAGE);
    }
}
