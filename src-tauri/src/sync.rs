use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use thiserror::Error;

use crate::profiles::{Profile, ProfileStore, SyncSettings};

/// Sensitive authentication/session files and folders that must NEVER be copied across profiles.
const FORBIDDEN_AUTH_NAMES: &[&str] = &[
    "Cookies",
    "Cookies-journal",
    "Local Storage",
    "Session Storage",
    ".credentials.json",
    "Network",
    "Local State",
    "Preferences",
];

/// Summary returned after synchronizing shared non-sensitive configuration from the master profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SyncReport {
    pub master_profile_id: String,
    pub target_profiles_synced: usize,
    pub claude_md_copied: usize,
    pub mcp_files_updated: usize,
    pub skill_and_command_files_copied: usize,
}

#[derive(Debug, Error)]
pub enum SyncError {
    #[error("Aucun profil maître n'est sélectionné dans les paramètres.")]
    NoMasterProfile,

    #[error("Le profil maître '{0}' est introuvable.")]
    MasterProfileNotFound(String),

    #[error("Erreur d'entrée/sortie lors de la synchronisation : {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON invalide dans '{path}' : {source}")]
    InvalidJson {
        path: String,
        #[source]
        source: serde_json::Error,
    },
}

/// Returns true if at least one sync option is enabled.
pub fn has_any_sync_enabled(options: &SyncSettings) -> bool {
    options.sync_claude_md || options.sync_mcp_servers || options.sync_skills_and_commands
}

/// Synchronizes enabled config items from the configured master profile to all other profiles.
pub fn sync_all_profiles(store: &ProfileStore) -> Result<SyncReport, SyncError> {
    let settings = store.settings();
    let master_id = settings
        .master_profile_id
        .as_deref()
        .ok_or(SyncError::NoMasterProfile)?;

    let master = store
        .get_profile(master_id)
        .ok_or_else(|| SyncError::MasterProfileNotFound(master_id.to_string()))?;

    let mut report = SyncReport {
        master_profile_id: master.id.clone(),
        target_profiles_synced: 0,
        claude_md_copied: 0,
        mcp_files_updated: 0,
        skill_and_command_files_copied: 0,
    };

    if !has_any_sync_enabled(&settings.sync_options) {
        return Ok(report);
    }

    for target in store.list_profiles() {
        if target.id == master.id {
            continue;
        }
        sync_single_target(master, target, &settings.sync_options, &mut report)?;
    }

    Ok(report)
}

/// Synchronizes enabled config items from the configured master profile into one target profile.
pub fn sync_target_profile_if_configured(
    store: &ProfileStore,
    target_id: &str,
) -> Result<Option<SyncReport>, SyncError> {
    let settings = store.settings();
    let Some(master_id) = settings.master_profile_id.as_deref() else {
        return Ok(None);
    };
    if master_id == target_id || !has_any_sync_enabled(&settings.sync_options) {
        return Ok(None);
    }

    let master = store
        .get_profile(master_id)
        .ok_or_else(|| SyncError::MasterProfileNotFound(master_id.to_string()))?;
    let Some(target) = store.get_profile(target_id) else {
        return Ok(None);
    };

    let mut report = SyncReport {
        master_profile_id: master.id.clone(),
        target_profiles_synced: 0,
        claude_md_copied: 0,
        mcp_files_updated: 0,
        skill_and_command_files_copied: 0,
    };
    sync_single_target(master, target, &settings.sync_options, &mut report)?;
    Ok(Some(report))
}

fn sync_single_target(
    master: &Profile,
    target: &Profile,
    options: &SyncSettings,
    report: &mut SyncReport,
) -> Result<(), SyncError> {
    fs::create_dir_all(&target.app_data_dir)?;
    fs::create_dir_all(&target.claude_config_dir)?;

    if options.sync_claude_md {
        let src_md = master.claude_config_dir.join("CLAUDE.md");
        if src_md.is_file() {
            let dst_md = target.claude_config_dir.join("CLAUDE.md");
            atomic_copy_file(&src_md, &dst_md)?;
            report.claude_md_copied += 1;
        }
    }

    if options.sync_mcp_servers {
        let desktop_pairs = [
            (
                master
                    .app_data_dir
                    .join("Claude")
                    .join("claude_desktop_config.json"),
                target
                    .app_data_dir
                    .join("Claude")
                    .join("claude_desktop_config.json"),
            ),
            (
                master.claude_config_dir.join(".claude.json"),
                target.claude_config_dir.join(".claude.json"),
            ),
        ];

        for (src_json, dst_json) in desktop_pairs {
            if sync_json_mcp_servers(&src_json, &dst_json)? {
                report.mcp_files_updated += 1;
            }
        }
    }

    if options.sync_skills_and_commands {
        for folder in ["skills", "commands"] {
            let src_dir = master.claude_config_dir.join(folder);
            if src_dir.is_dir() {
                let dst_dir = target.claude_config_dir.join(folder);
                report.skill_and_command_files_copied += copy_non_sensitive_dir(&src_dir, &dst_dir)?;
            }
        }
    }

    report.target_profiles_synced += 1;
    Ok(())
}

/// Copies ONLY the `mcpServers` field from `src_file` into `dst_file`, leaving all
/// other keys (such as OAuth session metadata or UI preferences) untouched.
fn sync_json_mcp_servers(src_file: &Path, dst_file: &Path) -> Result<bool, SyncError> {
    if !src_file.is_file() {
        return Ok(false);
    }

    let src_val = read_json_object(src_file)?;
    let Some(mcp_servers) = src_val.get("mcpServers") else {
        return Ok(false);
    };

    let mut dst_obj = if dst_file.is_file() {
        read_json_object(dst_file)?
    } else {
        Map::new()
    };

    dst_obj.insert("mcpServers".to_string(), mcp_servers.clone());

    if let Some(parent) = dst_file.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(&Value::Object(dst_obj)).map_err(|source| {
        SyncError::InvalidJson {
            path: dst_file.display().to_string(),
            source,
        }
    })?;
    atomic_write_bytes(dst_file, json.as_bytes())?;
    Ok(true)
}

fn read_json_object(path: &Path) -> Result<Map<String, Value>, SyncError> {
    let content = fs::read_to_string(path)?;
    if content.trim().is_empty() {
        return Ok(Map::new());
    }

    let value: Value =
        serde_json::from_str(&content).map_err(|source| SyncError::InvalidJson {
            path: path.display().to_string(),
            source,
        })?;

    Ok(match value {
        Value::Object(map) => map,
        _ => Map::new(),
    })
}

fn copy_non_sensitive_dir(src: &Path, dst: &Path) -> Result<usize, std::io::Error> {
    fs::create_dir_all(dst)?;
    let mut copied = 0usize;

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();
        if is_forbidden_auth_name(&name_str) {
            continue;
        }

        let src_path = entry.path();
        let dst_path = dst.join(&file_name);
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            copied += copy_non_sensitive_dir(&src_path, &dst_path)?;
        } else if file_type.is_file() {
            atomic_copy_file(&src_path, &dst_path)?;
            copied += 1;
        }
    }

    Ok(copied)
}

fn is_forbidden_auth_name(name: &str) -> bool {
    FORBIDDEN_AUTH_NAMES
        .iter()
        .any(|forbidden| name.eq_ignore_ascii_case(forbidden))
}

fn atomic_copy_file(src: &Path, dst: &Path) -> Result<(), std::io::Error> {
    let bytes = fs::read(src)?;
    atomic_write_bytes(dst, &bytes)
}

fn atomic_write_bytes(dst: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = dst.with_extension("sync.tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, dst)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::{AppSettings, CreateProfileInput};
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_base_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("claude-launcher-sync-{label}-{nanos}"))
    }

    #[test]
    fn sync_copies_claude_md_mcp_and_skills_without_touching_auth_files() {
        let base_dir = temp_base_dir("selective");
        let mut store = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();

        let master = store
            .create_profile(CreateProfileInput {
                name: "Master".into(),
                badge_color: None,
            })
            .unwrap();
        let target = store
            .create_profile(CreateProfileInput {
                name: "Secondary".into(),
                badge_color: None,
            })
            .unwrap();

        // Populate master configuration + auth files that must never be shared.
        fs::create_dir_all(master.app_data_dir.join("Claude").join("Local Storage")).unwrap();
        fs::create_dir_all(master.app_data_dir.join("Claude").join("Session Storage")).unwrap();
        fs::write(
            master.app_data_dir.join("Claude").join("Cookies"),
            b"MASTER_COOKIE",
        )
        .unwrap();
        fs::write(
            master
                .app_data_dir
                .join("Claude")
                .join("Local Storage")
                .join("leveldb"),
            b"MASTER_LS",
        )
        .unwrap();
        fs::write(
            master
                .app_data_dir
                .join("Claude")
                .join("Session Storage")
                .join("ss"),
            b"MASTER_SS",
        )
        .unwrap();
        fs::write(
            master
                .app_data_dir
                .join("Claude")
                .join("claude_desktop_config.json"),
            r#"{"mcpServers":{"fs":{"command":"npx"}},"windowState":"max"}"#,
        )
        .unwrap();

        fs::write(master.claude_config_dir.join("CLAUDE.md"), "# Master rules").unwrap();
        fs::write(
            master.claude_config_dir.join(".credentials.json"),
            r#"{"token":"MASTER_SECRET"}"#,
        )
        .unwrap();
        fs::write(
            master.claude_config_dir.join(".claude.json"),
            r#"{"mcpServers":{"git":{"command":"uvx"}},"oauthAccount":{"email":"master@example.com"}}"#,
        )
        .unwrap();
        fs::create_dir_all(master.claude_config_dir.join("skills").join("demo")).unwrap();
        fs::create_dir_all(master.claude_config_dir.join("commands")).unwrap();
        fs::write(
            master
                .claude_config_dir
                .join("skills")
                .join("demo")
                .join("SKILL.md"),
            "# Skill",
        )
        .unwrap();
        // Even if a forbidden file sits inside skills/, it must be skipped.
        fs::write(
            master
                .claude_config_dir
                .join("skills")
                .join(".credentials.json"),
            b"NEVER",
        )
        .unwrap();
        fs::write(
            master.claude_config_dir.join("commands").join("review.md"),
            "# Review",
        )
        .unwrap();

        // Populate target auth & existing personal settings that must be preserved.
        fs::create_dir_all(target.app_data_dir.join("Claude").join("Local Storage")).unwrap();
        fs::create_dir_all(target.app_data_dir.join("Claude").join("Session Storage")).unwrap();
        fs::write(
            target.app_data_dir.join("Claude").join("Cookies"),
            b"TARGET_COOKIE",
        )
        .unwrap();
        fs::write(
            target
                .app_data_dir
                .join("Claude")
                .join("Local Storage")
                .join("leveldb"),
            b"TARGET_LS",
        )
        .unwrap();
        fs::write(
            target
                .app_data_dir
                .join("Claude")
                .join("Session Storage")
                .join("ss"),
            b"TARGET_SS",
        )
        .unwrap();
        fs::write(
            target
                .app_data_dir
                .join("Claude")
                .join("claude_desktop_config.json"),
            r#"{"preferences":{"theme":"dark"},"mcpServers":{"old":{"command":"old"}}}"#,
        )
        .unwrap();
        fs::write(
            target.claude_config_dir.join(".credentials.json"),
            r#"{"token":"TARGET_SECRET"}"#,
        )
        .unwrap();
        fs::write(
            target.claude_config_dir.join(".claude.json"),
            r#"{"oauthAccount":{"email":"target@example.com"}}"#,
        )
        .unwrap();

        store
            .update_settings(AppSettings {
                master_profile_id: Some(master.id.clone()),
                sync_options: SyncSettings {
                    sync_claude_md: true,
                    sync_mcp_servers: true,
                    sync_skills_and_commands: true,
                },
                ..AppSettings::default()
            })
            .unwrap();

        let report = sync_all_profiles(&store).unwrap();
        assert_eq!(report.master_profile_id, master.id);
        assert_eq!(report.target_profiles_synced, 1);
        assert_eq!(report.claude_md_copied, 1);
        assert_eq!(report.mcp_files_updated, 2);
        assert_eq!(report.skill_and_command_files_copied, 2);

        // Verify shared content arrived.
        assert_eq!(
            fs::read_to_string(target.claude_config_dir.join("CLAUDE.md")).unwrap(),
            "# Master rules"
        );
        assert!(target
            .claude_config_dir
            .join("skills")
            .join("demo")
            .join("SKILL.md")
            .is_file());
        assert!(target
            .claude_config_dir
            .join("commands")
            .join("review.md")
            .is_file());
        assert!(!target
            .claude_config_dir
            .join("skills")
            .join(".credentials.json")
            .exists());

        // Verify MCP servers merged without overwriting other keys.
        let desktop_json: Value = serde_json::from_str(
            &fs::read_to_string(
                target
                    .app_data_dir
                    .join("Claude")
                    .join("claude_desktop_config.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(desktop_json["preferences"]["theme"], "dark");
        assert_eq!(desktop_json["mcpServers"]["fs"]["command"], "npx");
        assert!(desktop_json.get("windowState").is_none());

        let claude_json: Value = serde_json::from_str(
            &fs::read_to_string(target.claude_config_dir.join(".claude.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(claude_json["oauthAccount"]["email"], "target@example.com");
        assert_eq!(claude_json["mcpServers"]["git"]["command"], "uvx");

        // Verify auth files remained untouched.
        assert_eq!(
            fs::read(target.app_data_dir.join("Claude").join("Cookies")).unwrap(),
            b"TARGET_COOKIE"
        );
        assert_eq!(
            fs::read(
                target
                    .app_data_dir
                    .join("Claude")
                    .join("Local Storage")
                    .join("leveldb")
            )
            .unwrap(),
            b"TARGET_LS"
        );
        assert_eq!(
            fs::read(
                target
                    .app_data_dir
                    .join("Claude")
                    .join("Session Storage")
                    .join("ss")
            )
            .unwrap(),
            b"TARGET_SS"
        );
        assert_eq!(
            fs::read_to_string(target.claude_config_dir.join(".credentials.json")).unwrap(),
            r#"{"token":"TARGET_SECRET"}"#
        );

        let _ = fs::remove_dir_all(&base_dir);
    }

    #[test]
    fn sync_requires_master_profile() {
        let base_dir = temp_base_dir("no-master");
        let store = ProfileStore::load_from_base_dir(base_dir.clone()).unwrap();
        let err = sync_all_profiles(&store).unwrap_err();
        assert!(matches!(err, SyncError::NoMasterProfile));
        let _ = fs::remove_dir_all(&base_dir);
    }
}
