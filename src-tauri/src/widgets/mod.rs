use serde_json::Value;

pub mod agents;
pub mod claude;
pub mod codex;
pub mod github;
pub mod system;

pub struct Def {
    pub id: &'static str,
    pub title: &'static str,
    pub interval_secs: u64,
    /// Too big for the bar; only shows in the panel.
    pub panel_only: bool,
    /// What a new user needs for this widget to work (shown in settings).
    pub needs: &'static str,
}

pub const ALL: &[Def] = &[
    Def { id: "claude", title: "Claude", interval_secs: 180, panel_only: false, needs: "Claude Code signed in (run `claude` once)" },
    Def { id: "codex", title: "Codex", interval_secs: 180, panel_only: false, needs: "Codex CLI signed in with ChatGPT" },
    Def { id: "github", title: "GitHub", interval_secs: 300, panel_only: false, needs: "GitHub CLI signed in (`gh auth login`)" },
    Def { id: "heatmap", title: "Contributions", interval_secs: 300, panel_only: true, needs: "GitHub CLI signed in (`gh auth login`)" },
    Def { id: "system", title: "System", interval_secs: 3, panel_only: false, needs: "" },
    Def { id: "agents", title: "Agents", interval_secs: 5, panel_only: false, needs: "Claude Code or Codex; lists the sessions running on this PC" },
];

pub fn def(id: &str) -> Option<&'static Def> {
    ALL.iter().find(|d| d.id == id)
}

pub fn fetch(id: &str) -> Result<Value, String> {
    match id {
        "claude" => claude::fetch(),
        "codex" => codex::fetch(),
        "github" => github::fetch_summary(),
        "heatmap" => github::calendar(None),
        "system" => system::fetch(),
        "agents" => agents::fetch(),
        _ => Err(format!("Unknown widget {id}")),
    }
}
