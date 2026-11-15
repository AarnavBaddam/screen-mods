use chrono::{DateTime, Local, Utc};
use std::process::Command;

/// A Command that never flashes a console window on Windows.
pub fn cmd(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// "resets in 2h 14m" within a day, "resets Tue 3:10 PM" after that.
pub fn fmt_reset(at: DateTime<Utc>) -> String {
    let mins = (at - Utc::now()).num_minutes();
    if mins <= 0 {
        return "resets now".into();
    }
    if mins < 24 * 60 {
        return format!("resets in {}h {}m", mins / 60, mins % 60);
    }
    format!("resets {}", at.with_timezone(&Local).format("%a %-I:%M %p"))
}

/// GUI apps on macOS/Linux start with a minimal PATH; add the usual install dirs so gh, codex and claude resolve.
pub fn widen_path() {
    #[cfg(not(windows))]
    {
        let home = dirs::home_dir().unwrap_or_default();
        let extra = [
            "/opt/homebrew/bin".into(),
            "/usr/local/bin".into(),
            home.join(".local/bin"),
            home.join(".npm-global/bin"),
            home.join(".cargo/bin"),
            home.join(".bun/bin"),
        ];
        let mut paths: Vec<std::path::PathBuf> = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
        for p in extra {
            if !paths.contains(&p) {
                paths.push(p);
            }
        }
        if let Ok(joined) = std::env::join_paths(paths) {
            std::env::set_var("PATH", joined);
        }
    }
}
