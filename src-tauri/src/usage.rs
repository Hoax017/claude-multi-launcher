//! Plan usage per profile.
//!
//! By default it is read from the `plan-usage-history.json` file that Claude
//! Desktop itself writes in its data folder, with no network call. Desktop
//! adds a sample at most every 5 minutes, usually every 15, and none while
//! it is closed.
//!
//! With the opt-in "live usage" setting, a background loop also asks
//! Anthropic's usage endpoint every few minutes, with the profile's own
//! Claude Code (CLI) OAuth access token read from `.credentials.json`. The
//! token is sent only to api.anthropic.com and is never refreshed here: a
//! refresh rotates the refresh token and could sign out a running CLI. A
//! profile whose token expired falls back to the Desktop file.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Anthropic endpoint Claude Code uses for its own `/usage` view.
const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";
/// Delay between two live requests for the same profile.
pub const LIVE_INTERVAL: Duration = Duration::from_secs(120);
/// A token that expires sooner than this is treated as expired.
const TOKEN_MARGIN_MS: u64 = 60_000;

/// Latest known plan usage of a profile.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlanUsage {
    /// Percentage used in the rolling 5-hour window.
    pub five_hour: u8,
    /// Percentage used in the 7-day window.
    pub seven_day: u8,
    /// When this value was measured (ms since epoch).
    pub sampled_at_ms: u64,
    /// True when it comes from the live API, false from Desktop's file.
    #[serde(default)]
    pub live: bool,
    /// When the 5-hour window resets (ms since epoch), live values only.
    #[serde(default)]
    pub five_hour_resets_at_ms: Option<u64>,
    /// When the 7-day window resets (ms since epoch), live values only.
    #[serde(default)]
    pub seven_day_resets_at_ms: Option<u64>,
}

#[derive(Deserialize)]
struct History {
    #[serde(default)]
    samples: Vec<Sample>,
}

#[derive(Deserialize)]
struct Sample {
    t: u64,
    u: SampleUsage,
}

#[derive(Deserialize)]
struct SampleUsage {
    #[serde(default)]
    fh: f64,
    #[serde(default)]
    sd: f64,
}

fn to_pct(v: f64) -> u8 {
    v.round().clamp(0.0, 100.0) as u8
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Reads the most recent usage sample from a Claude Desktop data folder.
pub fn read_plan_usage(user_data_dir: &Path) -> Option<PlanUsage> {
    let raw = fs::read_to_string(user_data_dir.join("plan-usage-history.json")).ok()?;
    let history: History = serde_json::from_str(&raw).ok()?;
    let last = history.samples.iter().max_by_key(|s| s.t)?;
    Some(PlanUsage {
        five_hour: to_pct(last.u.fh),
        seven_day: to_pct(last.u.sd),
        sampled_at_ms: last.t,
        live: false,
        five_hour_resets_at_ms: None,
        seven_day_resets_at_ms: None,
    })
}

// ---- Live usage --------------------------------------------------------

static LIVE_ENABLED: AtomicBool = AtomicBool::new(false);

fn live_store() -> &'static Mutex<HashMap<String, PlanUsage>> {
    static STORE: OnceLock<Mutex<HashMap<String, PlanUsage>>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Turns live usage on or off. Turning it off forgets every live value.
pub fn set_live_enabled(enabled: bool) {
    LIVE_ENABLED.store(enabled, Ordering::Relaxed);
    if !enabled {
        if let Ok(mut store) = live_store().lock() {
            store.clear();
        }
    }
}

pub fn live_enabled() -> bool {
    LIVE_ENABLED.load(Ordering::Relaxed)
}

/// Records (or with `None` forgets) the live value of a profile.
pub fn store_live(profile_id: &str, usage: Option<PlanUsage>) {
    if let Ok(mut store) = live_store().lock() {
        match usage {
            Some(u) if live_enabled() => {
                store.insert(profile_id.to_string(), u);
            }
            _ => {
                store.remove(profile_id);
            }
        }
    }
}

/// Usage shown for a profile: the newest of the live value and Desktop's file.
pub fn current_usage(profile_id: &str, user_data_dir: &Path) -> Option<PlanUsage> {
    let desktop = read_plan_usage(user_data_dir);
    let live = live_enabled()
        .then(|| live_store().lock().ok()?.get(profile_id).copied())
        .flatten();
    match (live, desktop) {
        (Some(l), Some(d)) => Some(if d.sampled_at_ms > l.sampled_at_ms { d } else { l }),
        (l, d) => l.or(d),
    }
}

/// The CLI access token of a profile, if present and not about to expire.
/// Never logged or returned to the frontend.
pub fn cli_access_token(claude_config_dir: &Path) -> Option<String> {
    let raw = fs::read_to_string(claude_config_dir.join(".credentials.json")).ok()?;
    let value: Value = serde_json::from_str(&raw).ok()?;
    let oauth = value.get("claudeAiOauth")?;
    let expires_at = oauth.get("expiresAt")?.as_u64()?;
    if expires_at <= now_ms() + TOKEN_MARGIN_MS {
        return None;
    }
    oauth
        .get("accessToken")?
        .as_str()
        .filter(|t| !t.is_empty())
        .map(str::to_string)
}

/// Asks Anthropic's usage endpoint with a CLI access token.
pub fn fetch_live_usage(token: &str) -> Result<PlanUsage, String> {
    let body: Value = ureq::get(USAGE_URL)
        .timeout(Duration::from_secs(15))
        .set("Authorization", &format!("Bearer {token}"))
        .set("anthropic-beta", "oauth-2025-04-20")
        .set("User-Agent", "claude-launcher")
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(code, _) => format!("HTTP {code}"),
            other => other.kind().to_string(),
        })?
        .into_json()
        .map_err(|e| e.to_string())?;
    parse_live_usage(&body, now_ms()).ok_or_else(|| "Unexpected usage response.".to_string())
}

fn parse_live_usage(body: &Value, sampled_at_ms: u64) -> Option<PlanUsage> {
    let window = |key: &str| -> Option<(u8, Option<u64>)> {
        let w = body.get(key)?;
        let pct = to_pct(w.get("utilization")?.as_f64()?);
        let resets = w.get("resets_at").and_then(Value::as_str).and_then(parse_rfc3339_ms);
        Some((pct, resets))
    };
    let (five_hour, five_hour_resets_at_ms) = window("five_hour")?;
    let (seven_day, seven_day_resets_at_ms) = window("seven_day").unwrap_or((0, None));
    Some(PlanUsage {
        five_hour,
        seven_day,
        sampled_at_ms,
        live: true,
        five_hour_resets_at_ms,
        seven_day_resets_at_ms,
    })
}

/// Parses `YYYY-MM-DDTHH:MM:SS[.frac](Z|±HH:MM)` into ms since epoch.
fn parse_rfc3339_ms(s: &str) -> Option<u64> {
    let b = s.as_bytes();
    if b.len() < 20 || b[4] != b'-' || b[7] != b'-' || !matches!(b[10], b'T' | b't' | b' ') {
        return None;
    }
    let num = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, se) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let mut i = 19;
    let mut ms = 0i64;
    if b.get(i) == Some(&b'.') {
        let start = i + 1;
        i = start;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        let frac = s.get(start..i)?;
        let digits: String = frac.chars().chain("000".chars()).take(3).collect();
        ms = digits.parse().ok()?;
    }
    let offset_min = match b.get(i)? {
        b'Z' | b'z' => 0,
        sign @ (b'+' | b'-') => {
            let oh = num(i + 1..i + 3)?;
            let om = num(i + 4..i + 6)?;
            let m = oh * 60 + om;
            if *sign == b'+' { m } else { -m }
        }
        _ => return None,
    };
    // Days from civil date (Howard Hinnant's algorithm).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + h * 3600 + mi * 60 + se - offset_min * 60;
    u64::try_from(secs * 1000 + ms).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_latest_sample_and_handles_missing_file() {
        let dir = std::env::temp_dir().join(format!("cml-usage-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(read_plan_usage(&dir), None);

        fs::write(
            dir.join("plan-usage-history.json"),
            r#"{"version":2,"samples":[
                {"t":2000,"org":"b","u":{"fh":46.4,"sd":9}},
                {"t":1000,"org":"a","u":{"fh":100,"sd":81}}
            ]}"#,
        )
        .unwrap();
        assert_eq!(
            read_plan_usage(&dir),
            Some(PlanUsage {
                five_hour: 46,
                seven_day: 9,
                sampled_at_ms: 2000,
                live: false,
                five_hour_resets_at_ms: None,
                seven_day_resets_at_ms: None,
            })
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_rfc3339_with_fraction_and_offset() {
        assert_eq!(parse_rfc3339_ms("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            parse_rfc3339_ms("2026-12-02T06:49:59.616369+00:00"),
            Some(1_796_194_199_616)
        );
        assert_eq!(parse_rfc3339_ms("2026-12-02T08:49:59+02:00"), Some(1_796_194_199_000));
        assert_eq!(parse_rfc3339_ms("garbage"), None);
    }

    #[test]
    fn parses_live_response() {
        let body: Value = serde_json::from_str(
            r#"{"five_hour":{"utilization":8.0,"resets_at":"1970-01-01T00:00:01Z"},
                "seven_day":{"utilization":84.6,"resets_at":null},"extra":1}"#,
        )
        .unwrap();
        let u = parse_live_usage(&body, 42).unwrap();
        assert_eq!((u.five_hour, u.seven_day, u.sampled_at_ms, u.live), (8, 85, 42, true));
        assert_eq!(u.five_hour_resets_at_ms, Some(1000));
        assert_eq!(u.seven_day_resets_at_ms, None);
        assert!(parse_live_usage(&serde_json::json!({}), 0).is_none());
    }

    #[test]
    fn expired_or_missing_token_is_ignored() {
        let dir = std::env::temp_dir().join(format!("cml-token-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(cli_access_token(&dir), None);
        fs::write(
            dir.join(".credentials.json"),
            r#"{"claudeAiOauth":{"accessToken":"old","expiresAt":1000}}"#,
        )
        .unwrap();
        assert_eq!(cli_access_token(&dir), None);
        let later = now_ms() + 3_600_000;
        fs::write(
            dir.join(".credentials.json"),
            format!(r#"{{"claudeAiOauth":{{"accessToken":"fresh","expiresAt":{later}}}}}"#),
        )
        .unwrap();
        assert_eq!(cli_access_token(&dir).as_deref(), Some("fresh"));
        let _ = fs::remove_dir_all(&dir);
    }
}
