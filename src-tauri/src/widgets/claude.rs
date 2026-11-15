use crate::util::fmt_reset;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};

// Undocumented endpoint used by Claude Code's /usage; the shape may change.
const URL: &str = "https://api.anthropic.com/api/oauth/usage";

pub fn parse(j: &Value) -> Result<Value, String> {
    let rows: Vec<Value> = [("5h", "five_hour"), ("Week", "seven_day"), ("Week (Opus)", "seven_day_opus")]
        .iter()
        .filter_map(|(label, key)| {
            let w = j.get(key)?;
            let pct = w.get("utilization")?.as_f64()?.round() as i64;
            let sub = w["resets_at"]
                .as_str()
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|d| fmt_reset(d.with_timezone(&Utc)))
                .unwrap_or_default();
            Some(json!({ "label": label, "pct": pct, "sub": sub }))
        })
        .collect();
    let Some(first) = rows.first() else {
        let keys: Vec<&String> = j.as_object().map(|o| o.keys().collect()).unwrap_or_default();
        return Err(format!("Unexpected usage response: {keys:?}"));
    };
    let pct = first["pct"].as_i64().unwrap_or(0);
    Ok(json!({ "strip": format!("Claude {pct}%"), "pct": pct, "panel": rows }))
}

/// Claude Code keeps its login in ~/.claude/.credentials.json, or in the Keychain on macOS.
fn credentials() -> Result<Value, String> {
    let file = dirs::home_dir().ok_or("No home folder")?.join(".claude").join(".credentials.json");
    if let Ok(s) = std::fs::read_to_string(&file) {
        return serde_json::from_str(&s).map_err(|e| e.to_string());
    }
    #[cfg(target_os = "macos")]
    {
        let out = crate::util::cmd("security")
            .args(["find-generic-password", "-s", "Claude Code-credentials", "-w"])
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            return serde_json::from_slice(&out.stdout).map_err(|e| e.to_string());
        }
    }
    Err("Not signed in to Claude Code. Run `claude` once to sign in.".into())
}

pub fn fetch() -> Result<Value, String> {
    let creds = credentials()?;
    let o = &creds["claudeAiOauth"];
    let token = o["accessToken"].as_str().ok_or("No Claude login token found")?;
    // Never refresh the token here: rotating the refresh token could sign Claude Code out.
    if o["expiresAt"].as_i64().is_some_and(|t| t < Utc::now().timestamp_millis()) {
        return Err("Login token expired. Open Claude Code to refresh it.".into());
    }
    let mut res = ureq::get(URL)
        .header("Authorization", &format!("Bearer {token}"))
        .header("anthropic-beta", "oauth-2025-04-20")
        .call()
        .map_err(|e| format!("Usage request failed: {e}"))?;
    let j: Value = res.body_mut().read_json().map_err(|e| e.to_string())?;
    parse(&j)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_buckets_and_skips_null() {
        let in2h = (Utc::now() + chrono::Duration::minutes(125)).to_rfc3339();
        let r = parse(&json!({
            "five_hour": { "utilization": 42.4, "resets_at": in2h },
            "seven_day": { "utilization": 10, "resets_at": null },
            "seven_day_opus": null
        }))
        .unwrap();
        assert_eq!(r["strip"], "Claude 42%");
        assert_eq!(r["panel"].as_array().unwrap().len(), 2);
        assert!(r["panel"][0]["sub"].as_str().unwrap().starts_with("resets in 2h"));
    }

    #[test]
    fn unexpected_shape_names_keys() {
        let e = parse(&json!({ "error": "x" })).unwrap_err();
        assert!(e.contains("error"));
    }
}
