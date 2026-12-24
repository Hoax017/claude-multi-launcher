//! "Copy a conversation": copies one Claude Code session (Desktop Code tab or
//! CLI) from one profile to other profiles.
//!
//! The source is a launcher profile or the default Claude installation
//! (read only); targets are always launcher profiles.
//!
//! A session is made of:
//! - its transcript: `<claude-config>/projects/<cwd slug>/<cli id>.jsonl`, plus
//!   an optional `<cli id>/` folder next to it (subagents, tool results) and
//!   `<claude-config>/file-history/<cli id>/` (rewind checkpoints);
//! - for Desktop sessions only, a metadata file:
//!   `<user data>/claude-code-sessions/<account uuid>/<org uuid>/local_<id>.json`.
//!
//! On Windows and macOS, a profile's Claude Desktop runs without
//! `CLAUDE_CONFIG_DIR` (never set on Windows, not carried to the app on macOS),
//! so its transcripts live in `~/.claude`.
//!
//! Each copy is a fork: it gets new session ids, so the source and every
//! target continue their own version without overwriting each other. Chat
//! conversations (claude.ai) are stored by Anthropic per account and are out
//! of scope.

use std::collections::hash_map::RandomState;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::launcher::desktop_user_data_dir;
use crate::profiles::Profile;

/// Lines read from a transcript to find its title and working directory.
const TITLE_SCAN_LINES: usize = 400;
/// Most recent sessions listed per profile.
const MAX_LISTED: usize = 300;
/// Metadata keys tied to the source account (connectors, tool snapshot).
const ACCOUNT_BOUND_KEYS: &[&str] = &["remoteMcpServersConfig", "toolSurfaceSnapshot"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ConversationKind {
    Desktop,
    Cli,
}

/// Source id of the default installation. `slugify_name` never produces `@`,
/// so no profile can use it.
pub const DEFAULT_SOURCE_ID: &str = "@default";

/// Where sessions are read from.
#[derive(Debug, Clone)]
pub struct SessionSource {
    pub id: String,
    /// Claude Desktop data folder (holds `claude-code-sessions`).
    pub user_data_dir: PathBuf,
    pub claude_config_dir: PathBuf,
}

impl From<&Profile> for SessionSource {
    fn from(profile: &Profile) -> Self {
        Self {
            id: profile.id.clone(),
            user_data_dir: desktop_user_data_dir(profile),
            claude_config_dir: profile.claude_config_dir.clone(),
        }
    }
}

impl SessionSource {
    /// The default installation: Claude Desktop's own data and `~/.claude`.
    /// Either folder may be missing.
    pub fn default_install() -> Option<Self> {
        let user_data_dir = crate::import_check::detect_desktop_data_dir()
            .or_else(|| dirs::config_dir().map(|d| d.join("Claude")))?;
        let claude_config_dir = dirs::home_dir()?.join(".claude");
        Some(Self {
            id: DEFAULT_SOURCE_ID.into(),
            user_data_dir,
            claude_config_dir,
        })
    }
}

/// One copyable session of a source.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConversationSummary {
    /// Opaque id passed back to `copy_conversation`.
    pub key: String,
    pub kind: ConversationKind,
    pub title: String,
    pub cwd: Option<String>,
    pub last_activity_ms: u64,
    pub archived: bool,
    /// Key of the listed session this one was started from.
    pub parent_key: Option<String>,
}

/// Outcome of a copy, per target profile.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CopyConversationReport {
    /// Targets that received the session.
    pub copied: Vec<String>,
    /// Copied targets that are running: restart them to see the session.
    pub restart_needed: Vec<String>,
    /// Targets where the Desktop Code tab was never used: only the
    /// transcript was copied (reachable with `claude --resume`).
    pub cli_only: Vec<String>,
    /// Targets that failed, with the error.
    pub failed: Vec<(String, String)>,
}

/// Transcript folders that can hold sessions, own folder first.
fn transcript_roots(claude_config_dir: &Path) -> Vec<PathBuf> {
    let mut roots = vec![claude_config_dir.to_path_buf()];
    // Tests never touch the real home folder.
    if cfg!(all(any(windows, target_os = "macos"), not(test))) {
        if let Some(home) = dirs::home_dir() {
            roots.push(home.join(".claude"));
        }
    }
    roots
}

fn sessions_root(user_data_dir: &Path) -> PathBuf {
    user_data_dir.join("claude-code-sessions")
}

fn mtime_ms(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn is_uuid(s: &str) -> bool {
    s.len() == 36
        && s.chars().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                c == '-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
}

/// Finds `<root>/projects/*/<cli id>.jsonl` in the given roots, newest first.
fn find_transcript(roots: &[PathBuf], cli_id: &str) -> Option<PathBuf> {
    let file_name = format!("{cli_id}.jsonl");
    let mut found: Vec<PathBuf> = Vec::new();
    for root in roots {
        let Ok(entries) = fs::read_dir(root.join("projects")) else { continue };
        for entry in entries.flatten() {
            let candidate = entry.path().join(&file_name);
            if candidate.is_file() {
                found.push(candidate);
            }
        }
    }
    found.into_iter().max_by_key(|p| mtime_ms(p))
}

/// Desktop metadata files: `<root>/<account>/<org>/local_*.json`.
fn desktop_metadata_files(user_data_dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(accounts) = fs::read_dir(sessions_root(user_data_dir)) else { return out };
    for account in accounts.flatten().filter(|e| e.path().is_dir()) {
        let Ok(orgs) = fs::read_dir(account.path()) else { continue };
        for org in orgs.flatten().filter(|e| e.path().is_dir()) {
            let Ok(files) = fs::read_dir(org.path()) else { continue };
            for file in files.flatten() {
                let name = file.file_name().to_string_lossy().to_string();
                if name.starts_with("local_") && name.ends_with(".json") {
                    out.push(file.path());
                }
            }
        }
    }
    out
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// Title and cwd of a CLI transcript, from its first lines.
fn scan_transcript(path: &Path) -> (Option<String>, Option<String>) {
    let Ok(file) = fs::File::open(path) else { return (None, None) };
    let mut ai_title = None;
    let mut custom_title = None;
    let mut first_prompt = None;
    let mut cwd = None;
    for line in BufReader::new(file).lines().take(TITLE_SCAN_LINES).map_while(Result::ok) {
        let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
        let str_of = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        match v.get("type").and_then(Value::as_str) {
            Some("custom-title") => custom_title = str_of("customTitle").or(custom_title),
            Some("ai-title") => ai_title = str_of("aiTitle").or(ai_title),
            Some("summary") if ai_title.is_none() => ai_title = str_of("summary"),
            Some("last-prompt") if first_prompt.is_none() => first_prompt = str_of("lastPrompt"),
            Some("user") if first_prompt.is_none() => {
                first_prompt = v
                    .pointer("/message/content")
                    .and_then(|c| match c {
                        Value::String(s) => Some(s.clone()),
                        Value::Array(parts) => parts
                            .iter()
                            .find_map(|p| p.get("text").and_then(Value::as_str))
                            .map(str::to_string),
                        _ => None,
                    })
                    .filter(|s| !s.starts_with('<'));
            }
            _ => {}
        }
        if cwd.is_none() {
            cwd = str_of("cwd");
        }
    }
    let title = custom_title.or(ai_title).or_else(|| {
        first_prompt.map(|p| {
            let p = p.trim().replace('\n', " ");
            if p.chars().count() > 80 {
                format!("{}...", p.chars().take(80).collect::<String>())
            } else {
                p
            }
        })
    });
    (title, cwd)
}

/// Removes from the default installation's list the sessions that belong to a
/// profile's Desktop: their transcripts share `~/.claude`, so they would show
/// up as terminal sessions of the default installation.
pub fn hide_profile_sessions(items: &mut Vec<ConversationSummary>, profiles: &[Profile]) {
    let owned: HashSet<String> = profiles
        .iter()
        .flat_map(|p| desktop_metadata_files(&desktop_user_data_dir(p)))
        .filter_map(|path| read_json(&path)?.get("cliSessionId")?.as_str().map(str::to_string))
        .collect();
    items.retain(|item| {
        item.kind != ConversationKind::Cli
            || !Path::new(&item.key)
                .file_stem()
                .and_then(|s| s.to_str())
                .is_some_and(|id| owned.contains(id))
    });
}

/// Lists the sessions of a source that can be copied, newest first.
pub fn list_conversations(source: &SessionSource) -> Vec<ConversationSummary> {
    let mut out = Vec::new();
    let mut desktop_cli_ids = HashSet::new();
    // Desktop session id -> key, and child key -> parent session id.
    let mut keys_by_id = HashMap::new();
    let mut parent_ids = HashMap::new();

    for meta_path in desktop_metadata_files(&source.user_data_dir) {
        let Some(meta) = read_json(&meta_path) else { continue };
        let str_of = |k: &str| meta.get(k).and_then(Value::as_str).map(str::to_string);
        let Some(cli_id) = str_of("cliSessionId") else { continue };
        desktop_cli_ids.insert(cli_id.clone());
        let Ok(rel) = meta_path.strip_prefix(sessions_root(&source.user_data_dir)) else { continue };
        let key = format!("desktop:{}", rel.to_string_lossy().replace('\\', "/"));
        if let Some(id) = str_of("sessionId") {
            keys_by_id.insert(id, key.clone());
        }
        if let Some(parent) = meta.pointer("/spawnedFrom/sessionId").and_then(Value::as_str) {
            parent_ids.insert(key.clone(), parent.to_string());
        }
        out.push(ConversationSummary {
            key,
            kind: ConversationKind::Desktop,
            title: str_of("title").unwrap_or_else(|| cli_id.clone()),
            cwd: str_of("cwd"),
            last_activity_ms: meta
                .get("lastActivityAt")
                .and_then(Value::as_u64)
                .unwrap_or_else(|| mtime_ms(&meta_path)),
            archived: meta.get("isArchived").and_then(Value::as_bool).unwrap_or(false),
            parent_key: None,
        });
    }

    // CLI sessions live in the source's own config folder only.
    if let Ok(projects) = fs::read_dir(source.claude_config_dir.join("projects")) {
        let mut cli: Vec<(PathBuf, u64)> = Vec::new();
        for project in projects.flatten().filter(|e| e.path().is_dir()) {
            let Ok(files) = fs::read_dir(project.path()) else { continue };
            for file in files.flatten() {
                let path = file.path();
                let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
                if path.extension().is_some_and(|e| e == "jsonl")
                    && is_uuid(stem)
                    && !desktop_cli_ids.contains(stem)
                {
                    cli.push((path.clone(), mtime_ms(&path)));
                }
            }
        }
        cli.sort_by(|a, b| b.1.cmp(&a.1));
        for (path, mtime) in cli.into_iter().take(MAX_LISTED) {
            let (title, cwd) = scan_transcript(&path);
            let Some(title) = title else { continue }; // empty or tool-only session
            let Ok(rel) = path.strip_prefix(&source.claude_config_dir) else { continue };
            out.push(ConversationSummary {
                key: format!("cli:{}", rel.to_string_lossy().replace('\\', "/")),
                kind: ConversationKind::Cli,
                title,
                cwd,
                last_activity_ms: mtime,
                archived: false,
                parent_key: None,
            });
        }
    }

    out.sort_by(|a, b| b.last_activity_ms.cmp(&a.last_activity_ms));
    out.truncate(MAX_LISTED);
    for item in &mut out {
        item.parent_key = parent_ids
            .get(&item.key)
            .and_then(|id| keys_by_id.get(id))
            .cloned();
    }
    out
}

/// Rejects keys that could escape the profile folders.
fn safe_rel(rel: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(rel);
    let ok = !rel.is_empty()
        && path
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)));
    ok.then_some(path).ok_or_else(|| "Invalid conversation key.".to_string())
}

/// Random UUID v4 (uniqueness only, not for security).
fn new_uuid() -> String {
    let mut bytes = [0u8; 16];
    for (i, chunk) in bytes.chunks_mut(8).enumerate() {
        let mut h = RandomState::new().build_hasher();
        h.write_u128(std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
        h.write_usize(i);
        chunk.copy_from_slice(&h.finish().to_le_bytes());
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32])
}

/// `<account>/<org>` folder the target's Desktop stores Code sessions in.
fn target_session_dir(profile: &Profile) -> Option<PathBuf> {
    let user_data = desktop_user_data_dir(profile);
    let config = read_json(&user_data.join("config.json"))?;
    let account = config.get("lastKnownAccountUuid")?.as_str()?.to_string();
    if !is_uuid(&account) {
        return None;
    }
    let account_dir = sessions_root(&user_data).join(&account);

    let org_matching = |owner: Option<&Value>, org_key: &str| -> Option<String> {
        let owner = owner?;
        (owner.get("accountUuid")?.as_str()? == account)
            .then(|| owner.get(org_key)?.as_str().map(str::to_string))
            .flatten()
            .filter(|o| is_uuid(o))
    };
    let org = org_matching(config.get("sshTransportFlagLastAnswer"), "orgUuid")
        .or_else(|| {
            // Most recently used org folder of this account.
            fs::read_dir(&account_dir)
                .ok()?
                .flatten()
                .filter(|e| e.path().is_dir())
                .filter(|e| is_uuid(&e.file_name().to_string_lossy()))
                .max_by_key(|e| mtime_ms(&e.path()))
                .map(|e| e.file_name().to_string_lossy().to_string())
        })
        .or_else(|| {
            let cli = read_json(&profile.claude_config_dir.join(".claude.json"))?;
            org_matching(cli.get("oauthAccount"), "organizationUuid")
        })?;
    Some(account_dir.join(org))
}

fn write_atomic(dst: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = dst.with_extension("copy.tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, dst)
}

fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let to = dst.join(entry.file_name());
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir(&entry.path(), &to)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), &to)?;
        }
    }
    Ok(())
}

/// Transcript text with the new session id, without the source's
/// `session-owner` lines (the target account adds its own on resume).
fn rewrite_transcript(text: &str, old_id: &str, new_id: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        if line.contains("\"type\":\"session-owner\"") {
            continue;
        }
        out.push_str(&line.replace(old_id, new_id));
        out.push('\n');
    }
    out
}

/// What is copied, resolved once from the source.
struct SourceSession {
    cli_id: String,
    transcript: PathBuf,
    metadata: Option<Value>,
}

fn resolve_source(source: &SessionSource, key: &str) -> Result<SourceSession, String> {
    if let Some(rel) = key.strip_prefix("desktop:") {
        let meta_path = sessions_root(&source.user_data_dir).join(safe_rel(rel)?);
        let meta = read_json(&meta_path).ok_or("Conversation not found.")?;
        let cli_id = meta
            .get("cliSessionId")
            .and_then(Value::as_str)
            .filter(|id| is_uuid(id))
            .ok_or("Conversation has no transcript.")?
            .to_string();
        let transcript = find_transcript(&transcript_roots(&source.claude_config_dir), &cli_id)
            .ok_or("Conversation transcript not found.")?;
        Ok(SourceSession { cli_id, transcript, metadata: Some(meta) })
    } else if let Some(rel) = key.strip_prefix("cli:") {
        let transcript = source.claude_config_dir.join(safe_rel(rel)?);
        let cli_id = transcript
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| is_uuid(s))
            .ok_or("Invalid conversation key.")?
            .to_string();
        if !transcript.is_file() {
            return Err("Conversation transcript not found.".into());
        }
        Ok(SourceSession { cli_id, transcript, metadata: None })
    } else {
        Err("Invalid conversation key.".into())
    }
}

/// Copies the session into one target. Returns false when only the
/// transcript could be copied (Desktop session, target never used Code).
fn copy_into(session: &SourceSession, target: &Profile) -> Result<bool, String> {
    let io = |e: std::io::Error| e.to_string();
    let new_id = new_uuid();
    let project_dir_name = session
        .transcript
        .parent()
        .and_then(|p| p.file_name())
        .ok_or("Invalid transcript path.")?;
    let text = fs::read_to_string(&session.transcript).map_err(io)?;
    let rewritten = rewrite_transcript(&text, &session.cli_id, &new_id);

    // Transcript into every folder the target reads sessions from.
    let source_project = session.transcript.parent().unwrap_or(Path::new(""));
    let source_root = session.transcript.ancestors().nth(3).unwrap_or(Path::new(""));
    for root in transcript_roots(&target.claude_config_dir) {
        let project = root.join("projects").join(project_dir_name);
        write_atomic(&project.join(format!("{new_id}.jsonl")), rewritten.as_bytes()).map_err(io)?;
        let extra = source_project.join(&session.cli_id);
        if extra.is_dir() {
            copy_dir(&extra, &project.join(&new_id)).map_err(io)?;
        }
        let history = source_root.join("file-history").join(&session.cli_id);
        if history.is_dir() {
            copy_dir(&history, &root.join("file-history").join(&new_id)).map_err(io)?;
        }
    }

    let Some(meta) = &session.metadata else { return Ok(true) };
    let Some(dir) = target_session_dir(target) else { return Ok(false) };
    let mut meta = meta.clone();
    if let Value::Object(map) = &mut meta {
        for key in ACCOUNT_BOUND_KEYS {
            map.remove(*key);
        }
        let local_id = format!("local_{}", new_uuid());
        map.insert("sessionId".into(), Value::String(local_id.clone()));
        map.insert("cliSessionId".into(), Value::String(new_id));
        map.insert("isArchived".into(), Value::Bool(false));
        let json = serde_json::to_string(&meta).map_err(|e| e.to_string())?;
        write_atomic(&dir.join(format!("{local_id}.json")), json.as_bytes()).map_err(io)?;
    }
    Ok(true)
}

/// Copies one session of `source` into each target profile.
/// `targets` carries live statuses (see `ProcessTracker::apply_statuses`).
pub fn copy_conversation(
    source: &SessionSource,
    key: &str,
    targets: &[Profile],
) -> Result<CopyConversationReport, String> {
    let session = resolve_source(source, key)?;
    let mut report = CopyConversationReport::default();
    for target in targets.iter().filter(|t| t.id != source.id) {
        match copy_into(&session, target) {
            Ok(full) => {
                report.copied.push(target.name.clone());
                if !full {
                    report.cli_only.push(target.name.clone());
                }
                let running = target.cli_running
                    || matches!(target.status, crate::profiles::ProfileStatus::Running { .. });
                if running {
                    report.restart_needed.push(target.name.clone());
                }
            }
            Err(e) => report.failed.push((target.name.clone(), e)),
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::{CreateProfileInput, ProfileStore};

    fn store(label: &str) -> ProfileStore {
        let nanos = std::time::SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("claude-launcher-conv-{label}-{nanos}"));
        ProfileStore::load_from_base_dir(dir).unwrap()
    }

    const ACC: &str = "11111111-1111-4111-8111-111111111111";
    const ORG: &str = "22222222-2222-4222-8222-222222222222";
    const CLI: &str = "33333333-3333-4333-8333-333333333333";

    #[test]
    fn copies_desktop_session_as_fork_into_target_account() {
        let mut s = store("desktop");
        let a = s.create_profile(CreateProfileInput { name: "A".into(), badge_color: None }).unwrap();
        let b = s.create_profile(CreateProfileInput { name: "B".into(), badge_color: None }).unwrap();

        let project = a.claude_config_dir.join("projects").join("C--work");
        fs::create_dir_all(&project).unwrap();
        fs::write(
            project.join(format!("{CLI}.jsonl")),
            format!(
                "{{\"type\":\"user\",\"sessionId\":\"{CLI}\",\"message\":{{\"content\":\"hello\"}}}}\n\
                 {{\"type\":\"session-owner\",\"accountUuid\":\"x\",\"sessionId\":\"{CLI}\"}}\n"
            ),
        )
        .unwrap();
        let meta_dir = sessions_root(&desktop_user_data_dir(&a)).join(ACC).join(ORG);
        fs::create_dir_all(&meta_dir).unwrap();
        fs::write(
            meta_dir.join("local_abc.json"),
            format!(
                r#"{{"sessionId":"local_abc","cliSessionId":"{CLI}","title":"Bug fix","lastActivityAt":5,"remoteMcpServersConfig":[]}}"#
            ),
        )
        .unwrap();

        // Target signed in to another account/org.
        let b_user = desktop_user_data_dir(&b);
        fs::create_dir_all(&b_user).unwrap();
        let acc_b = "44444444-4444-4444-8444-444444444444";
        let org_b = "55555555-5555-4555-8555-555555555555";
        fs::write(
            b_user.join("config.json"),
            format!(r#"{{"lastKnownAccountUuid":"{acc_b}","sshTransportFlagLastAnswer":{{"accountUuid":"{acc_b}","orgUuid":"{org_b}"}}}}"#),
        )
        .unwrap();

        let list = list_conversations(&(&a).into());
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].title, "Bug fix");
        assert_eq!(list[0].kind, ConversationKind::Desktop);

        let report = copy_conversation(&(&a).into(), &list[0].key, &[a.clone(), b.clone()]).unwrap();
        assert_eq!(report.copied, vec!["B".to_string()]);
        assert!(report.failed.is_empty() && report.cli_only.is_empty());

        let copied = desktop_metadata_files(&desktop_user_data_dir(&b));
        assert_eq!(copied.len(), 1);
        assert!(copied[0].starts_with(sessions_root(&desktop_user_data_dir(&b)).join(acc_b).join(org_b)));
        let meta = read_json(&copied[0]).unwrap();
        let new_cli = meta["cliSessionId"].as_str().unwrap();
        assert_ne!(new_cli, CLI);
        assert!(meta.get("remoteMcpServersConfig").is_none());

        let text = fs::read_to_string(
            b.claude_config_dir.join("projects").join("C--work").join(format!("{new_cli}.jsonl")),
        )
        .unwrap();
        assert!(!text.contains(CLI) && !text.contains("session-owner"));
        assert!(text.contains(new_cli));
    }

    #[test]
    fn lists_and_copies_cli_session_and_rejects_bad_keys() {
        let mut s = store("cli");
        let a = s.create_profile(CreateProfileInput { name: "A".into(), badge_color: None }).unwrap();
        let b = s.create_profile(CreateProfileInput { name: "B".into(), badge_color: None }).unwrap();
        let project = a.claude_config_dir.join("projects").join("C--repo");
        fs::create_dir_all(&project).unwrap();
        fs::write(
            project.join(format!("{CLI}.jsonl")),
            format!("{{\"type\":\"ai-title\",\"aiTitle\":\"Refactor\",\"sessionId\":\"{CLI}\"}}\n"),
        )
        .unwrap();

        let list = list_conversations(&(&a).into());
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].kind, ConversationKind::Cli);
        assert_eq!(list[0].title, "Refactor");

        let report = copy_conversation(&(&a).into(), &list[0].key, &[b.clone()]).unwrap();
        assert_eq!(report.copied, vec!["B".to_string()]);
        assert_eq!(list_conversations(&(&b).into()).len(), 1);

        assert!(copy_conversation(&(&a).into(), "cli:../../etc/x.jsonl", &[b]).is_err());
    }

    #[test]
    fn links_a_side_session_to_its_parent() {
        let mut s = store("tree");
        let a = s.create_profile(CreateProfileInput { name: "A".into(), badge_color: None }).unwrap();
        let dir = sessions_root(&desktop_user_data_dir(&a)).join(ACC).join(ORG);
        fs::create_dir_all(&dir).unwrap();
        let write = |name: &str, extra: &str| {
            fs::write(
                dir.join(format!("{name}.json")),
                format!(r#"{{"sessionId":"{name}","cliSessionId":"{CLI}","title":"{name}"{extra}}}"#),
            )
            .unwrap();
        };
        write("local_parent", "");
        write("local_child", r#","spawnedFrom":{"sessionId":"local_parent"}"#);
        write("local_orphan", r#","spawnedFrom":{"sessionId":"local_gone"}"#);

        let list = list_conversations(&(&a).into());
        let parent_of = |title: &str| list.iter().find(|c| c.title == title).unwrap().parent_key.clone();
        let parent = list.iter().find(|c| c.title == "local_parent").unwrap();
        assert_eq!(parent_of("local_child"), Some(parent.key.clone()));
        assert_eq!(parent_of("local_orphan"), None);
        assert_eq!(parent_of("local_parent"), None);
    }

    #[test]
    fn copies_from_a_source_outside_the_store() {
        let mut s = store("default");
        let b = s.create_profile(CreateProfileInput { name: "B".into(), badge_color: None }).unwrap();
        let root = b.app_data_dir.parent().unwrap().join("native");
        // Desktop folder not named "Claude", no CLI session besides its own.
        let source = SessionSource {
            id: DEFAULT_SOURCE_ID.into(),
            user_data_dir: root.join("Claude-Data"),
            claude_config_dir: root.join("dot-claude"),
        };
        let project = source.claude_config_dir.join("projects").join("C--work");
        fs::create_dir_all(&project).unwrap();
        fs::write(
            project.join(format!("{CLI}.jsonl")),
            format!("{{\"type\":\"user\",\"sessionId\":\"{CLI}\",\"message\":{{\"content\":\"hello\"}}}}\n"),
        )
        .unwrap();
        // Works without any Desktop folder.
        assert_eq!(list_conversations(&source)[0].kind, ConversationKind::Cli);

        let meta_dir = sessions_root(&source.user_data_dir).join(ACC).join(ORG);
        fs::create_dir_all(&meta_dir).unwrap();
        fs::write(
            meta_dir.join("local_abc.json"),
            format!(r#"{{"cliSessionId":"{CLI}","title":"Native"}}"#),
        )
        .unwrap();
        let list = list_conversations(&source);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].kind, ConversationKind::Desktop);

        // A transcript owned by a profile's Desktop is not a default session.
        let owner_dir = sessions_root(&desktop_user_data_dir(&b)).join(ACC).join(ORG);
        fs::create_dir_all(&owner_dir).unwrap();
        let owner = owner_dir.join("local_owner.json");
        fs::write(&owner, format!(r#"{{"cliSessionId":"{CLI}"}}"#)).unwrap();
        let mut cli_view = list_conversations(&SessionSource {
            user_data_dir: root.join("none"),
            ..source.clone()
        });
        assert_eq!(cli_view.len(), 1);
        hide_profile_sessions(&mut cli_view, std::slice::from_ref(&b));
        assert!(cli_view.is_empty());
        fs::remove_file(owner).unwrap();

        let report = copy_conversation(&source, &list[0].key, &[b.clone()]).unwrap();
        assert_eq!(report.copied, vec!["B".to_string()]);
        assert_eq!(list_conversations(&(&b).into()).len(), 1);
    }
}
