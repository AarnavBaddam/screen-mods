//! Coding agents running on this machine: Claude Code sessions and Codex threads.

use super::codex;
use chrono::Utc;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessesToUpdate, System};

#[derive(Clone, Debug, PartialEq)]
pub struct Agent {
    pub tool: &'static str,
    pub name: String,
    pub folder: String,
    /// "waiting" (needs you), "working", or "idle".
    pub state: &'static str,
    /// Unix seconds of the last status change.
    pub since: i64,
}

fn folder_name(p: &str) -> String {
    Path::new(p).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| p.to_string())
}

fn claude_state(status: &str) -> &'static str {
    match status {
        "busy" => "working",
        "idle" => "idle",
        s if ["wait", "permission", "input", "approv"].iter().any(|k| s.contains(k)) => "waiting",
        _ => "idle",
    }
}

/// One status file per running Claude Code session: ~/.claude/sessions/<pid>.json.
pub fn parse_claude(session: &Value) -> Option<Agent> {
    let cwd = session["cwd"].as_str().unwrap_or_default();
    let name = session["name"].as_str().filter(|n| !n.is_empty()).map(String::from).unwrap_or_else(|| folder_name(cwd));
    let since = session["statusUpdatedAt"].as_i64().or(session["updatedAt"].as_i64()).unwrap_or(0) / 1000;
    Some(Agent { tool: "Claude Code", name, folder: folder_name(cwd), state: claude_state(session["status"].as_str()?), since })
}

fn claude() -> Vec<Agent> {
    let Some(dir) = dirs::home_dir().map(|h| h.join(".claude").join("sessions")) else { return vec![] };
    let sessions: Vec<Value> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| serde_json::from_str(&std::fs::read_to_string(e.path()).ok()?).ok())
        .collect();
    // A crashed session can leave its file behind: only count sessions whose process is alive.
    let pids: Vec<Pid> = sessions.iter().filter_map(|s| s["pid"].as_u64()).map(|p| Pid::from_u32(p as u32)).collect();
    let sys = System::new().ok().map(|mut s| {
        s.refresh_processes(ProcessesToUpdate::Some(&pids), true);
        s
    });
    let alive = |p: u64| sys.as_ref().is_none_or(|s| s.process(Pid::from_u32(p as u32)).is_some()); // can't check = assume alive
    sessions
        .iter()
        .filter(|s| s["pid"].as_u64().is_some_and(alive))
        .filter_map(parse_claude)
        .collect()
}

/// Threads from `thread/list`. Live status needs the shared daemon (Codex app open);
/// otherwise only threads touched in the last 10 minutes are shown, as idle.
pub fn parse_codex(list: &Value, now: i64) -> Vec<Agent> {
    list["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let updated = t["updatedAt"].as_i64().unwrap_or(0);
            let state = match t["status"]["type"].as_str() {
                Some("active") => {
                    let flags = t["status"]["activeFlags"].as_array().cloned().unwrap_or_default();
                    if flags.is_empty() { "working" } else { "waiting" }
                }
                _ if now - updated < 600 => "idle",
                _ => return None,
            };
            let preview: String = t["preview"].as_str().unwrap_or("Codex thread").chars().take(48).collect();
            let name = t["name"].as_str().filter(|n| !n.is_empty()).map(String::from).unwrap_or(preview);
            let tool = if t["parentThreadId"].is_string() { "Codex subagent" } else { "Codex" };
            Some(Agent { tool, name, folder: folder_name(t["cwd"].as_str().unwrap_or_default()), state, since: updated })
        })
        .collect()
}

// Codex costs a process spawn, so it refreshes every 30s while Claude refreshes every tick.
static CODEX: LazyLock<Mutex<Option<(Instant, Vec<Agent>)>>> = LazyLock::new(|| Mutex::new(None));

fn codex_agents() -> Vec<Agent> {
    if let Some((at, list)) = CODEX.lock().unwrap().as_ref() {
        if at.elapsed() < Duration::from_secs(30) {
            return list.clone();
        }
    }
    let params = json!({ "limit": 20, "sortKey": "updated_at" });
    let res = codex::rpc(&["app-server", "proxy"], "thread/list", params.clone(), Duration::from_secs(3))
        .or_else(|_| codex::rpc(&["app-server"], "thread/list", params, Duration::from_secs(15)));
    let list = res.map(|v| parse_codex(&v, Utc::now().timestamp())).unwrap_or_default(); // no Codex = no Codex agents
    *CODEX.lock().unwrap() = Some((Instant::now(), list.clone()));
    list
}

fn ago(since: i64, now: i64) -> String {
    match now - since {
        s if s < 60 => "just now".into(),
        s if s < 3600 => format!("{}m", s / 60),
        s if s < 86400 => format!("{}h", s / 3600),
        s => format!("{}d", s / 86400),
    }
}

pub fn summarize(mut agents: Vec<Agent>, now: i64) -> Value {
    let rank = |s: &str| match s { "waiting" => 0, "working" => 1, _ => 2 };
    agents.sort_by_key(|a| (rank(a.state), -a.since));
    let waiting = agents.iter().filter(|a| a.state == "waiting").count();
    let working = agents.iter().filter(|a| a.state == "working").count();
    let strip = match (agents.len(), waiting) {
        (0, _) => "No agents".to_string(),
        (n, 0) => format!("Agents {n} · {working} working"),
        (n, w) => format!("Agents {n} · {w} need{} you", if w == 1 { "s" } else { "" }),
    };
    let panel: Vec<Value> = if agents.is_empty() {
        vec![json!({ "label": "None running", "sub": "Start Claude Code or Codex and it shows up here." })]
    } else {
        agents
            .iter()
            .map(|a| {
                let state = match a.state { "waiting" => "Needs you", "working" => "Working", _ => "Idle" };
                json!({ "label": a.name, "state": a.state, "sub": format!("{} · {} · {state} · {}", a.tool, a.folder, ago(a.since, now)) })
            })
            .collect()
    };
    json!({ "strip": strip, "alert": waiting > 0, "panel": panel })
}

pub fn fetch() -> Result<Value, String> {
    let mut all = claude();
    all.extend(codex_agents());
    Ok(summarize(all, Utc::now().timestamp()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_session_file_maps_status() {
        let a = parse_claude(&json!({ "pid": 1, "cwd": "C:\\code\\screen_mods", "name": "build-widget", "status": "busy", "statusUpdatedAt": 1_000_000 })).unwrap();
        assert_eq!((a.name.as_str(), a.folder.as_str(), a.state, a.since), ("build-widget", "screen_mods", "working", 1000));
        assert_eq!(claude_state("waiting_for_permission"), "waiting");
        assert_eq!(claude_state("idle"), "idle");
    }

    #[test]
    fn codex_threads_live_recent_and_old() {
        let now = 10_000;
        let list = json!({ "data": [
            { "name": null, "preview": "Fix the login bug", "cwd": "/w/app", "updatedAt": 1, "status": { "type": "active", "activeFlags": ["waitingOnApproval"] } },
            { "name": "Refactor", "cwd": "/w/app", "updatedAt": 9_900, "status": { "type": "notLoaded" }, "parentThreadId": "x" },
            { "name": "Old", "cwd": "/w/app", "updatedAt": 1, "status": { "type": "notLoaded" } }
        ] });
        let a = parse_codex(&list, now);
        assert_eq!(a.len(), 2);
        assert_eq!((a[0].state, a[0].name.as_str()), ("waiting", "Fix the login bug"));
        assert_eq!((a[1].state, a[1].tool), ("idle", "Codex subagent"));
    }

    #[test]
    fn summary_puts_waiting_first_and_counts() {
        let mk = |state, since| Agent { tool: "Codex", name: "t".into(), folder: "f".into(), state, since };
        let s = summarize(vec![mk("idle", 5), mk("waiting", 1), mk("working", 3)], 100);
        assert_eq!(s["strip"], "Agents 3 · 1 needs you");
        assert_eq!(s["alert"], true);
        assert_eq!(s["panel"][0]["state"], "waiting");
        assert_eq!(summarize(vec![], 0)["strip"], "No agents");
    }
}
