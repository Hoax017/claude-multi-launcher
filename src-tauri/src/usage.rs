//! Plan usage per profile, read from the `plan-usage-history.json` file that
//! Claude Desktop itself writes in its data folder. No network call is made.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Latest known plan usage of a profile.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlanUsage {
    /// Percentage used in the rolling 5-hour window.
    pub five_hour: u8,
    /// Percentage used in the 7-day window.
    pub seven_day: u8,
    /// When Claude Desktop recorded this sample (ms since epoch).
    pub sampled_at_ms: u64,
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

/// Reads the most recent usage sample from a Claude Desktop data folder.
pub fn read_plan_usage(user_data_dir: &Path) -> Option<PlanUsage> {
    let raw = fs::read_to_string(user_data_dir.join("plan-usage-history.json")).ok()?;
    let history: History = serde_json::from_str(&raw).ok()?;
    let last = history.samples.iter().max_by_key(|s| s.t)?;
    Some(PlanUsage {
        five_hour: to_pct(last.u.fh),
        seven_day: to_pct(last.u.sd),
        sampled_at_ms: last.t,
    })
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
            Some(PlanUsage { five_hour: 46, seven_day: 9, sampled_at_ms: 2000 })
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
