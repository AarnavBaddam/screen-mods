use crate::util::{cmd, fmt_reset};
use chrono::{TimeZone, Utc};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::Stdio;
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn window_label(mins: Option<i64>) -> String {
    match mins {
        None | Some(0) => "Limit".into(),
        Some(m) if m < 1440 => format!("{}h", (m as f64 / 60.0).round()),
        Some(10080) => "Week".into(),
        Some(m) => format!("{}d", (m as f64 / 1440.0).round()),
    }
}

/// `res` is GetAccountRateLimitsResponse from `codex app-server` (resetsAt is unix seconds).
pub fn parse(res: &Value) -> Result<Value, String> {
    let rl = &res["rateLimits"];
    let rows: Vec<Value> = [&rl["primary"], &rl["secondary"]]
        .into_iter()
        .filter(|w| w.is_object())
        .map(|w| {
            let sub = w["resetsAt"]
                .as_i64()
                .and_then(|s| Utc.timestamp_opt(s, 0).single())
                .map(fmt_reset)
                .unwrap_or_default();
            json!({
                "label": window_label(w["windowDurationMins"].as_i64()),
                "pct": w["usedPercent"].as_f64().unwrap_or(0.0).round() as i64,
                "sub": sub,
            })
        })
        .collect();
    let top = rows
        .iter()
        .filter_map(|r| r["pct"].as_i64())
        .max()
        .ok_or("No Codex rate limits reported (signed in with ChatGPT?)")?;
    Ok(json!({ "strip": format!("Codex {top}%"), "pct": top, "panel": rows }))
}

fn read_rate_limits() -> Result<Value, String> {
    rpc(&["app-server"], "account/rateLimits/read", json!({ "excludeResetCreditDetails": true }), Duration::from_secs(20))
}

/// One JSON-RPC request to `codex <args>` (a fresh `app-server`, or `app-server proxy` for the shared daemon).
// shortcut: spawns a process per call (~1s CPU); keep one alive if polling gets frequent.
pub fn rpc(args: &[&str], method: &str, params: Value, timeout: Duration) -> Result<Value, String> {
    let mut child = cmd("codex")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => "Codex CLI not found. Install Codex and sign in.".to_string(),
            _ => e.to_string(),
        })?;
    let mut stdin = child.stdin.take().ok_or("no stdin")?;
    let stdout = child.stdout.take().ok_or("no stdout")?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let mut send = |v: Value| writeln!(stdin, "{v}").map_err(|e| e.to_string());

    let result = (|| {
        send(json!({ "method": "initialize", "id": 1, "params": {
            "clientInfo": { "name": "screen-mods", "title": null, "version": env!("CARGO_PKG_VERSION") },
            "capabilities": null } }))?;
        let deadline = Instant::now() + timeout;
        loop {
            let line = rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .map_err(|_| "codex app-server timed out".to_string())?;
            let Ok(m) = serde_json::from_str::<Value>(&line) else { continue };
            match m["id"].as_i64() {
                Some(1) => {
                    send(json!({ "method": "initialized" }))?;
                    send(json!({ "method": method, "id": 2, "params": params }))?;
                }
                Some(2) => {
                    return match m.get("error") {
                        Some(e) => Err(e["message"].as_str().unwrap_or("codex error").to_string()),
                        None => Ok(m["result"].clone()),
                    }
                }
                _ => {}
            }
        }
    })();
    let _ = child.kill();
    let _ = child.wait();
    result
}

pub fn fetch() -> Result<Value, String> {
    parse(&read_rate_limits()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_windows_and_strip_shows_highest() {
        let r = parse(&json!({ "rateLimits": {
            "primary": { "usedPercent": 12.6, "windowDurationMins": 300, "resetsAt": null },
            "secondary": { "usedPercent": 55, "windowDurationMins": 10080, "resetsAt": null }
        } }))
        .unwrap();
        assert_eq!(r["strip"], "Codex 55%");
        assert_eq!(r["panel"][0]["label"], "5h");
        assert_eq!(r["panel"][1]["label"], "Week");
    }

    #[test]
    fn thirty_day_window_and_empty() {
        let r = parse(&json!({ "rateLimits": { "primary": { "usedPercent": 43, "windowDurationMins": 43200 } } })).unwrap();
        assert_eq!(r["panel"][0]["label"], "30d");
        assert!(parse(&json!({ "rateLimits": { "primary": null } })).is_err());
    }
}
