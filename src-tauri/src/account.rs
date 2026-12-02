//! Which account is signed in on a profile, read from files that Claude
//! Desktop and the Claude Code CLI already keep in clear on disk.
//!
//! No network call is made and nothing is decrypted:
//! - CLI: `<CLAUDE_CONFIG_DIR>/.claude.json`, key `oauthAccount`, shown only
//!   while that same config dir holds a CLI credential (`.credentials.json`,
//!   or the macOS Keychain item for that dir).
//! - Desktop: the claude.ai IndexedDB (LevelDB) keeps the cached `account`
//!   record (V8-serialized). Records are matched against
//!   `config.json`'s `lastKnownAccountUuid`, so a stale record left by a
//!   previously signed-in account is never shown.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

/// Account signed in on one side (Desktop or CLI) of a profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct AccountInfo {
    pub email: String,
    /// Organization name, when known (CLI only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub organization_name: Option<String>,
}

const INDEXED_DB_DIR: &str = "IndexedDB/https_claude.ai_0.indexeddb.leveldb";
/// V8 one-byte string tag followed by the length (13) of `email_address`.
const EMAIL_KEY: &[u8] = b"\"\x0demail_address";
/// `uuid` key, then the one-byte string tag and length 36.
const UUID_KEY: &[u8] = b"uuid\"$";
const UUID_LOOKBACK: usize = 200;

fn mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn looks_like_email(s: &str) -> bool {
    if s.len() < 3 || s.len() > 254 {
        return false;
    }
    if !s.bytes().all(|b| b.is_ascii_graphic() && b != b'"' && b != b'\\') {
        return false;
    }
    let mut parts = s.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
}

/// Reads a V8 one-byte string (`"` tag, varint length, bytes) at `pos`.
fn read_v8_string(bytes: &[u8], mut pos: usize) -> Option<&str> {
    if *bytes.get(pos)? != b'"' {
        return None;
    }
    pos += 1;
    let mut len: usize = 0;
    let mut shift = 0;
    loop {
        let b = *bytes.get(pos)?;
        pos += 1;
        len |= ((b & 0x7f) as usize) << shift;
        if b & 0x80 == 0 {
            break;
        }
        shift += 7;
        if shift > 21 {
            return None;
        }
    }
    let raw = bytes.get(pos..pos.checked_add(len)?)?;
    std::str::from_utf8(raw).ok()
}

/// The account uuid written just before the email in the same record.
fn uuid_before(bytes: &[u8], email_key_pos: usize) -> Option<&str> {
    let start = email_key_pos.saturating_sub(UUID_LOOKBACK);
    let window = &bytes[start..email_key_pos];
    let at = window
        .windows(UUID_KEY.len())
        .rposition(|w| w == UUID_KEY)?;
    let from = start + at + UUID_KEY.len();
    let raw = bytes.get(from..from + 36)?;
    if !raw.iter().all(|b| b.is_ascii_hexdigit() || *b == b'-') {
        return None;
    }
    std::str::from_utf8(raw).ok()
}

/// Finds the email of the record whose uuid is `account_uuid` in raw bytes.
fn find_email_for_uuid(bytes: &[u8], account_uuid: &str) -> Option<String> {
    let mut from = 0;
    while let Some(rel) = bytes[from..]
        .windows(EMAIL_KEY.len())
        .position(|w| w == EMAIL_KEY)
    {
        let key_pos = from + rel;
        from = key_pos + EMAIL_KEY.len();
        if uuid_before(bytes, key_pos) != Some(account_uuid) {
            continue;
        }
        if let Some(email) = read_v8_string(bytes, from) {
            if looks_like_email(email) {
                return Some(email.to_string());
            }
        }
    }
    None
}

/// Uuid of the account currently signed in to Desktop, from `config.json`.
///
/// `lastKnownAccountUuid` survives a sign-out, so an (encrypted) OAuth token
/// cache must also be present. Only its presence is checked, never its value.
fn signed_in_account_uuid(user_data_dir: &Path) -> Option<String> {
    let raw = fs::read_to_string(user_data_dir.join("config.json")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let has_token = ["oauth:tokenCacheV2", "oauth:tokenCache"].iter().any(|k| {
        value
            .get(*k)
            .and_then(|v| v.as_str())
            .is_some_and(|s| !s.is_empty())
    });
    if !has_token {
        return None;
    }
    let uuid = value.get("lastKnownAccountUuid")?.as_str()?;
    (uuid.len() == 36).then(|| uuid.to_string())
}

/// LevelDB data files, the write-ahead `.log` first, then newest tables.
fn leveldb_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<(bool, Option<SystemTime>, PathBuf)> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter_map(|p| {
            let ext = p.extension()?.to_str()?;
            let is_log = ext == "log";
            (is_log || ext == "ldb").then(|| (is_log, mtime(&p), p))
        })
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    files.into_iter().map(|(_, _, p)| p).collect()
}

/// Email of the account signed in to Claude Desktop in `user_data_dir`.
pub fn read_desktop_account(user_data_dir: &Path) -> Option<AccountInfo> {
    let uuid = signed_in_account_uuid(user_data_dir)?;
    scan_desktop_account(user_data_dir, &uuid)
}

fn scan_desktop_account(user_data_dir: &Path, uuid: &str) -> Option<AccountInfo> {
    leveldb_files(&user_data_dir.join(INDEXED_DB_DIR))
        .iter()
        .filter_map(|f| fs::read(f).ok())
        .find_map(|bytes| find_email_for_uuid(&bytes, uuid))
        .map(|email| AccountInfo { email, organization_name: None })
}

/// True when `<CLAUDE_CONFIG_DIR>/.credentials.json` holds a Claude.ai OAuth
/// token. Only the presence of a token is checked, never its value.
fn has_credentials_file(claude_config_dir: &Path) -> bool {
    let Ok(raw) = fs::read_to_string(claude_config_dir.join(".credentials.json")) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return false;
    };
    let Some(oauth) = value.get("claudeAiOauth") else {
        return false;
    };
    ["accessToken", "refreshToken"].iter().any(|k| {
        oauth
            .get(*k)
            .and_then(|v| v.as_str())
            .is_some_and(|s| !s.is_empty())
    })
}

/// True when the CLI has a credential for `claude_config_dir`.
///
/// `oauthAccount` in `.claude.json` is only cached metadata: it can be left
/// behind by a sign-out or carried over from another config (for example the
/// global `~/.claude.json`), so it is never enough on its own.
fn cli_signed_in(claude_config_dir: &Path) -> bool {
    if has_credentials_file(claude_config_dir) {
        return true;
    }
    #[cfg(target_os = "macos")]
    {
        crate::import_check::keychain::has_code_credentials(claude_config_dir)
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

/// Account the Claude Code CLI is logged in with for `claude_config_dir`.
///
/// Reads only files inside `claude_config_dir`, and gives nothing when that
/// config has no CLI credential, even if `.claude.json` names an account.
pub fn read_cli_account(claude_config_dir: &Path) -> Option<AccountInfo> {
    if !cli_signed_in(claude_config_dir) {
        return None;
    }
    let raw = fs::read_to_string(claude_config_dir.join(".claude.json")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let oauth = value.get("oauthAccount")?;
    let email = oauth.get("emailAddress")?.as_str()?.trim();
    if !looks_like_email(email) {
        return None;
    }
    let organization_name = oauth
        .get("organizationName")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Some(AccountInfo { email: email.to_string(), organization_name })
}

fn hash_file_meta(path: &Path, h: &mut DefaultHasher) {
    path.hash(h);
    if let Ok(m) = fs::metadata(path) {
        m.len().hash(h);
        m.modified().ok().hash(h);
    }
}

fn leveldb_fingerprint(user_data_dir: &Path) -> u64 {
    let mut h = DefaultHasher::new();
    let mut files = leveldb_files(&user_data_dir.join(INDEXED_DB_DIR));
    files.sort();
    for f in &files {
        hash_file_meta(f, &mut h);
    }
    h.finish()
}

fn cli_fingerprint(claude_config_dir: &Path) -> u64 {
    let mut h = DefaultHasher::new();
    hash_file_meta(&claude_config_dir.join(".claude.json"), &mut h);
    hash_file_meta(&claude_config_dir.join(".credentials.json"), &mut h);
    h.finish()
}

/// Re-reads account files only when they changed since the last poll.
#[derive(Debug, Default)]
pub struct AccountCache {
    entries: HashMap<PathBuf, (u64, Option<AccountInfo>)>,
    /// Desktop: signed-in uuid, LevelDB fingerprint, result.
    desktop: HashMap<PathBuf, (Option<String>, u64, Option<AccountInfo>)>,
}

impl AccountCache {
    fn get_or_read(
        &mut self,
        key: PathBuf,
        fingerprint: u64,
        read: impl FnOnce() -> Option<AccountInfo>,
    ) -> Option<AccountInfo> {
        if let Some((fp, cached)) = self.entries.get(&key) {
            if *fp == fingerprint {
                return cached.clone();
            }
        }
        let value = read();
        self.entries.insert(key, (fingerprint, value.clone()));
        value
    }

    /// The IndexedDB log changes on almost every write while Desktop runs,
    /// so a found email is kept as long as the signed-in uuid is unchanged;
    /// the files are only rescanned while no email has been found yet.
    pub fn desktop(&mut self, user_data_dir: &Path) -> Option<AccountInfo> {
        let uuid = signed_in_account_uuid(user_data_dir);
        let key = user_data_dir.to_path_buf();
        if let Some((cached_uuid, fp, value)) = self.desktop.get(&key) {
            if *cached_uuid == uuid {
                if value.is_some() || uuid.is_none() {
                    return value.clone();
                }
                if *fp == leveldb_fingerprint(user_data_dir) {
                    return None;
                }
            }
        }
        let fp = leveldb_fingerprint(user_data_dir);
        let value = uuid
            .as_deref()
            .and_then(|u| scan_desktop_account(user_data_dir, u));
        self.desktop.insert(key, (uuid, fp, value.clone()));
        value
    }

    pub fn cli(&mut self, claude_config_dir: &Path) -> Option<AccountInfo> {
        let fp = cli_fingerprint(claude_config_dir);
        self.get_or_read(claude_config_dir.join(".claude.json"), fp, || {
            read_cli_account(claude_config_dir)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CURRENT: &str = "11111111-2222-3333-4444-555555555555";
    const OLD: &str = "99999999-8888-7777-6666-555555555555";

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cml-account-{name}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Synthetic V8-serialized `account` record, like the claude.ai cache.
    fn record(uuid: &str, email: &str) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(b"\x00\x07account o\"\x09tagged_id\"\x08user_abc");
        b.extend_from_slice(UUID_KEY);
        b.extend_from_slice(uuid.as_bytes());
        b.extend_from_slice(EMAIL_KEY);
        b.push(b'"');
        b.push(email.len() as u8);
        b.extend_from_slice(email.as_bytes());
        b.extend_from_slice(b"\"\x09full_name\"\x04Test");
        b
    }

    fn desktop_dir(name: &str, uuid: Option<&str>) -> PathBuf {
        let dir = temp_dir(name);
        fs::create_dir_all(dir.join(INDEXED_DB_DIR)).unwrap();
        if let Some(uuid) = uuid {
            fs::write(
                dir.join("config.json"),
                format!(r#"{{"lastKnownAccountUuid":"{uuid}","oauth:tokenCacheV2":"x"}}"#),
            )
            .unwrap();
        }
        dir
    }

    #[test]
    fn reads_desktop_email_of_current_account_only() {
        let dir = desktop_dir("current", Some(CURRENT));
        let mut bytes = record(OLD, "old@example.com");
        bytes.extend(record(CURRENT, "me@example.org"));
        fs::write(dir.join(INDEXED_DB_DIR).join("000005.ldb"), &bytes).unwrap();
        assert_eq!(
            read_desktop_account(&dir),
            Some(AccountInfo { email: "me@example.org".into(), organization_name: None })
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn signed_out_desktop_shows_nothing() {
        let dir = desktop_dir("signedout", None);
        fs::write(
            dir.join("config.json"),
            format!(r#"{{"lastKnownAccountUuid":"{CURRENT}"}}"#),
        )
        .unwrap();
        fs::write(
            dir.join(INDEXED_DB_DIR).join("000004.log"),
            record(CURRENT, "me@example.org"),
        )
        .unwrap();
        assert_eq!(read_desktop_account(&dir), None);
        let mut cache = AccountCache::default();
        assert_eq!(cache.desktop(&dir), None);

        fs::write(
            dir.join("config.json"),
            format!(r#"{{"lastKnownAccountUuid":"{CURRENT}","oauth:tokenCache":"x"}}"#),
        )
        .unwrap();
        assert_eq!(cache.desktop(&dir).unwrap().email, "me@example.org");

        fs::write(
            dir.join("config.json"),
            format!(r#"{{"lastKnownAccountUuid":"{CURRENT}","oauth:tokenCache":""}}"#),
        )
        .unwrap();
        assert_eq!(cache.desktop(&dir), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stale_record_alone_is_ignored() {
        let dir = desktop_dir("stale", Some(CURRENT));
        fs::write(
            dir.join(INDEXED_DB_DIR).join("000004.log"),
            record(OLD, "old@example.com"),
        )
        .unwrap();
        assert_eq!(read_desktop_account(&dir), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupted_length_is_rejected_and_next_hit_used() {
        let dir = desktop_dir("corrupt", Some(CURRENT));
        let mut broken = record(CURRENT, "me@example.org");
        // Simulate a compression back-reference splitting the literal.
        let at = broken.windows(4).position(|w| w == b"me@e").unwrap();
        broken[at + 3] = 0x14;
        fs::write(dir.join(INDEXED_DB_DIR).join("000004.log"), &broken).unwrap();
        assert_eq!(read_desktop_account(&dir), None);

        broken.extend(record(CURRENT, "me@example.org"));
        fs::write(dir.join(INDEXED_DB_DIR).join("000004.log"), &broken).unwrap();
        assert_eq!(read_desktop_account(&dir).unwrap().email, "me@example.org");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_files_give_nothing() {
        let dir = temp_dir("missing");
        assert_eq!(read_desktop_account(&dir), None);
        assert_eq!(read_cli_account(&dir), None);
        let no_config = desktop_dir("noconfig", None);
        fs::write(
            no_config.join(INDEXED_DB_DIR).join("000004.log"),
            record(CURRENT, "me@example.org"),
        )
        .unwrap();
        assert_eq!(read_desktop_account(&no_config), None);
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&no_config);
    }

    const CREDENTIALS: &str = r#"{"claudeAiOauth":{"accessToken":"x","refreshToken":"y"}}"#;

    #[test]
    fn reads_cli_oauth_account() {
        let dir = temp_dir("cli");
        fs::write(dir.join(".credentials.json"), CREDENTIALS).unwrap();
        fs::write(
            dir.join(".claude.json"),
            r#"{"numStartups":3,"oauthAccount":{"emailAddress":"dev@example.com","organizationName":"Acme"}}"#,
        )
        .unwrap();
        assert_eq!(
            read_cli_account(&dir),
            Some(AccountInfo {
                email: "dev@example.com".into(),
                organization_name: Some("Acme".into())
            })
        );

        fs::write(dir.join(".claude.json"), r#"{"numStartups":3}"#).unwrap();
        assert_eq!(read_cli_account(&dir), None);

        fs::write(
            dir.join(".claude.json"),
            r#"{"oauthAccount":{"emailAddress":"dev@example.com","organizationName":""}}"#,
        )
        .unwrap();
        assert_eq!(read_cli_account(&dir).unwrap().organization_name, None);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A profile never signed in to the CLI can still have an `oauthAccount`
    /// in its `.claude.json` (carried over from another config). Without a
    /// credential in that same dir, no email is shown.
    #[test]
    fn signed_out_cli_shows_nothing() {
        let dir = temp_dir("cli-signedout");
        fs::write(
            dir.join(".claude.json"),
            r#"{"oauthAccount":{"emailAddress":"other@example.com","organizationName":"Acme"}}"#,
        )
        .unwrap();
        assert_eq!(read_cli_account(&dir), None);
        let mut cache = AccountCache::default();
        assert_eq!(cache.cli(&dir), None);

        // A credentials file without a Claude.ai token (MCP only) is not a sign-in.
        fs::write(dir.join(".credentials.json"), r#"{"mcpOAuth":{}}"#).unwrap();
        assert_eq!(read_cli_account(&dir), None);
        fs::write(
            dir.join(".credentials.json"),
            r#"{"claudeAiOauth":{"accessToken":"","refreshToken":""}}"#,
        )
        .unwrap();
        assert_eq!(cache.cli(&dir), None);

        fs::write(dir.join(".credentials.json"), CREDENTIALS).unwrap();
        assert_eq!(cache.cli(&dir).unwrap().email, "other@example.com");

        fs::remove_file(dir.join(".credentials.json")).unwrap();
        assert_eq!(cache.cli(&dir), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cache_rereads_after_change() {
        let dir = temp_dir("cache");
        let mut cache = AccountCache::default();
        assert_eq!(cache.cli(&dir), None);
        fs::write(dir.join(".credentials.json"), CREDENTIALS).unwrap();
        fs::write(
            dir.join(".claude.json"),
            r#"{"oauthAccount":{"emailAddress":"dev@example.com"}}"#,
        )
        .unwrap();
        assert_eq!(cache.cli(&dir).unwrap().email, "dev@example.com");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn email_shape_checks() {
        assert!(looks_like_email("a.b+c@sub.example.co"));
        assert!(!looks_like_email("no-at.example.com"));
        assert!(!looks_like_email("a@b@c.com"));
        assert!(!looks_like_email("a@nodot"));
        assert!(!looks_like_email("a\u{14}@example.com"));
    }
}
