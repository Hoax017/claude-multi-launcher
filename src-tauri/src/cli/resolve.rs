//! Finds a profile from what the user typed after `start`.

use crate::profiles::{slugify_name, Profile};

#[derive(Debug, PartialEq, Eq)]
pub enum Resolution<'a> {
    Found(&'a Profile),
    /// Several profiles match equally well.
    Ambiguous(Vec<&'a Profile>),
    NotFound,
}

/// Lowercase, trimmed, inner whitespace collapsed to single spaces.
fn normalize(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn one_or_many(matches: Vec<&Profile>) -> Option<Resolution<'_>> {
    match matches.len() {
        0 => None,
        1 => Some(Resolution::Found(matches[0])),
        _ => Some(Resolution::Ambiguous(matches)),
    }
}

/// Resolves `query` against the profiles, first rule that matches wins:
/// 1. exact name, ignoring case and extra spaces;
/// 2. exact id, ignoring case;
/// 3. slug of the query equal to the id (`"Compte Perso"` finds
///    `compte-perso`, accents and punctuation included);
/// 4. unique name or id prefix (`"comp"` finds `Compte Perso`).
pub fn resolve_profile<'a>(profiles: &'a [Profile], query: &str) -> Resolution<'a> {
    let wanted = normalize(query);
    if wanted.is_empty() {
        return Resolution::NotFound;
    }

    let by_name = profiles.iter().filter(|p| normalize(&p.name) == wanted).collect();
    if let Some(r) = one_or_many(by_name) {
        return r;
    }

    if let Some(p) = profiles.iter().find(|p| p.id.to_lowercase() == wanted) {
        return Resolution::Found(p);
    }

    let slug = slugify_name(query);
    if !slug.is_empty() {
        if let Some(p) = profiles.iter().find(|p| p.id == slug) {
            return Resolution::Found(p);
        }
    }

    let by_prefix = profiles
        .iter()
        .filter(|p| {
            normalize(&p.name).starts_with(&wanted) || p.id.to_lowercase().starts_with(&wanted)
        })
        .collect();
    one_or_many(by_prefix).unwrap_or(Resolution::NotFound)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::ProfileStatus;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    fn profile(id: &str, name: &str) -> Profile {
        Profile {
            id: id.into(),
            name: name.into(),
            badge_color: "#D97757".into(),
            app_data_dir: PathBuf::new(),
            claude_config_dir: PathBuf::new(),
            status: ProfileStatus::Stopped,
            cli_running: false,
            desktop_version: None,
            pending_update: None,
            usage: None,
            desktop_account: None,
            cli_account: None,
            cli_recent_dirs: Vec::new(),
            env_vars: BTreeMap::new(),
            env_apply_to_desktop: false,
        }
    }

    fn sample() -> Vec<Profile> {
        vec![
            profile("perso", "Perso"),
            profile("compte-planity", "Compte Planity"),
            profile("compte-pro", "Compte Pro"),
            profile("equipe", "Équipe Données"),
        ]
    }

    fn found_id(r: Resolution<'_>) -> Option<String> {
        match r {
            Resolution::Found(p) => Some(p.id.clone()),
            _ => None,
        }
    }

    #[test]
    fn exact_name_ignores_case_and_spaces() {
        let p = sample();
        assert_eq!(found_id(resolve_profile(&p, "perso")).as_deref(), Some("perso"));
        assert_eq!(found_id(resolve_profile(&p, "PERSO")).as_deref(), Some("perso"));
        assert_eq!(
            found_id(resolve_profile(&p, "  compte   PLANITY ")).as_deref(),
            Some("compte-planity")
        );
        assert_eq!(
            found_id(resolve_profile(&p, "équipe données")).as_deref(),
            Some("equipe")
        );
    }

    #[test]
    fn id_and_slug_match() {
        let p = sample();
        assert_eq!(
            found_id(resolve_profile(&p, "COMPTE-PRO")).as_deref(),
            Some("compte-pro")
        );
        // Slug of the query: accents and punctuation.
        assert_eq!(
            found_id(resolve_profile(&p, "Compte_Planity")).as_deref(),
            Some("compte-planity")
        );
        assert_eq!(found_id(resolve_profile(&p, "EQUIPE")).as_deref(), Some("equipe"));
    }

    #[test]
    fn unique_prefix_matches_but_shared_prefix_is_ambiguous() {
        let p = sample();
        assert_eq!(found_id(resolve_profile(&p, "pers")).as_deref(), Some("perso"));
        assert_eq!(
            found_id(resolve_profile(&p, "compte pl")).as_deref(),
            Some("compte-planity")
        );
        match resolve_profile(&p, "compte") {
            Resolution::Ambiguous(list) => {
                let ids: Vec<&str> = list.iter().map(|p| p.id.as_str()).collect();
                assert_eq!(ids, ["compte-planity", "compte-pro"]);
            }
            other => panic!("expected ambiguous, got {other:?}"),
        }
    }

    #[test]
    fn id_prefix_matches() {
        let p = vec![profile("compte-planity", "Planity"), profile("compte-pero", "Pero")];
        assert_eq!(
            found_id(resolve_profile(&p, "compte-pl")).as_deref(),
            Some("compte-planity")
        );
        assert!(matches!(resolve_profile(&p, "compte"), Resolution::Ambiguous(l) if l.len() == 2));
    }

    #[test]
    fn exact_name_wins_over_prefix() {
        let p = vec![profile("work", "Work"), profile("work-2", "Work 2")];
        assert_eq!(found_id(resolve_profile(&p, "work")).as_deref(), Some("work"));
        assert_eq!(found_id(resolve_profile(&p, "work 2")).as_deref(), Some("work-2"));
    }

    #[test]
    fn duplicate_names_are_ambiguous() {
        let p = vec![profile("work", "Work"), profile("work-2", "work")];
        assert!(matches!(resolve_profile(&p, "WORK"), Resolution::Ambiguous(l) if l.len() == 2));
        // The id still picks one.
        assert_eq!(found_id(resolve_profile(&p, "work-2")).as_deref(), Some("work-2"));
    }

    #[test]
    fn unknown_or_empty_is_not_found() {
        let p = sample();
        assert_eq!(resolve_profile(&p, "nobody"), Resolution::NotFound);
        assert_eq!(resolve_profile(&p, "   "), Resolution::NotFound);
        assert_eq!(resolve_profile(&[], "perso"), Resolution::NotFound);
    }
}
