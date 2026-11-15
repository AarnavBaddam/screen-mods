use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, io, path::PathBuf};

pub const POSITIONS: [&str; 3] = ["taskbar-right", "taskbar-left", "top-center"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub widgets: Vec<String>,
    pub hidden_in_strip: Vec<String>,
    /// Monitor name; None = primary.
    pub display: Option<String>,
    pub position: String,
    /// Px from the anchored edge in taskbar modes.
    pub offset: i32,
    pub launchers: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            widgets: ["claude", "codex", "agents", "github", "system", "heatmap"].map(String::from).to_vec(),
            hidden_in_strip: vec![],
            display: None,
            position: "taskbar-right".into(),
            offset: 380,
            launchers: crate::launch::TARGETS.iter().map(|(id, _)| id.to_string()).collect(),
        }
    }
}

pub fn path() -> PathBuf {
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("screen-mods").join("config.json")
}

/// Settings come from the settings window over IPC: keep only known values.
pub fn sanitize(c: Config) -> Config {
    let keep = |list: Vec<String>, known: &dyn Fn(&str) -> bool| {
        let mut out: Vec<String> = vec![];
        for id in list {
            if known(&id) && !out.contains(&id) {
                out.push(id);
            }
        }
        out
    };
    let is_widget = |id: &str| crate::widgets::def(id).is_some();
    let is_launcher = |id: &str| crate::launch::TARGETS.iter().any(|(t, _)| *t == id);
    Config {
        widgets: keep(c.widgets, &is_widget),
        hidden_in_strip: keep(c.hidden_in_strip, &is_widget),
        display: c.display.filter(|d| !d.is_empty()),
        position: if POSITIONS.contains(&c.position.as_str()) { c.position } else { "taskbar-right".into() },
        offset: c.offset.clamp(0, 5000),
        launchers: keep(c.launchers, &is_launcher),
    }
}

pub fn load() -> Config {
    let Ok(raw) = fs::read_to_string(path()) else {
        let c = Config::default();
        let _ = save(&c);
        return c;
    };
    // Editors like Notepad may save a UTF-8 BOM, which serde_json rejects.
    let mut v: Value = serde_json::from_str(raw.trim_start_matches('\u{feff}')).unwrap_or_default();
    if let Some(d) = v.get_mut("display") {
        if !d.is_string() {
            *d = Value::Null; // the Electron build stored a numeric display id
        }
    }
    // A corrupt file falls back to defaults without being overwritten.
    sanitize(serde_json::from_value(v).unwrap_or_default())
}

pub fn save(c: &Config) -> io::Result<()> {
    let p = path();
    fs::create_dir_all(p.parent().unwrap())?;
    fs::write(p, serde_json::to_string_pretty(c)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_drops_unknown_and_duplicates() {
        let c = sanitize(Config {
            widgets: vec!["claude".into(), "nope".into(), "claude".into()],
            position: "sideways".into(),
            offset: -5,
            launchers: vec!["github".into(), "rm-rf".into()],
            ..Config::default()
        });
        assert_eq!(c.widgets, vec!["claude"]);
        assert_eq!(c.position, "taskbar-right");
        assert_eq!(c.offset, 0);
        assert_eq!(c.launchers, vec!["github"]);
    }

    #[test]
    fn bom_prefixed_json_parses() {
        let raw = "\u{feff}{\"position\":\"top-center\"}";
        let v: Value = serde_json::from_str(raw.trim_start_matches('\u{feff}')).unwrap();
        assert_eq!(v["position"], "top-center");
    }
}
