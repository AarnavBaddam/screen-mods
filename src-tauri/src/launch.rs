use std::process::Command;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

pub const TARGETS: &[(&str, &str)] = &[
    ("claude", "Claude"),
    ("codex", "Codex"),
    ("claude-code", "Claude Code"),
    ("codex-cli", "Codex CLI"),
    ("github", "GitHub"),
];

/// A desktop app to try before falling back to its website.
struct DesktopApp {
    /// Windows Store package family name and app id (fixed per store app).
    win_package: &'static str,
    win_app_id: &'static str,
    /// macOS .app names to try in /Applications.
    mac_names: &'static [&'static str],
    url: &'static str,
}

const CLAUDE: DesktopApp = DesktopApp {
    win_package: "Claude_pzs8sxrjxfjjc",
    win_app_id: "Claude",
    mac_names: &["Claude"],
    url: "https://claude.ai",
};
const CODEX: DesktopApp = DesktopApp {
    win_package: "OpenAI.Codex_2p2nqsd0c76g0",
    win_app_id: "App",
    mac_names: &["Codex", "ChatGPT"],
    url: "https://chatgpt.com/codex",
};

pub fn open(app: &AppHandle, id: &str) -> Result<(), String> {
    match id {
        "claude" => open_app(app, &CLAUDE),
        "codex" => open_app(app, &CODEX),
        "claude-code" => terminal("claude"),
        "codex-cli" => terminal("codex"),
        "github" => url(app, &crate::widgets::github::profile_url()),
        _ => Err(format!("Unknown launcher {id}")),
    }
}

pub fn url(app: &AppHandle, url: &str) -> Result<(), String> {
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

fn open_app(app: &AppHandle, a: &DesktopApp) -> Result<(), String> {
    #[cfg(windows)]
    {
        let installed = dirs::data_local_dir().is_some_and(|d| d.join("Packages").join(a.win_package).exists());
        if installed {
            let target = format!("shell:AppsFolder\\{}!{}", a.win_package, a.win_app_id);
            return Command::new("explorer.exe").arg(target).spawn().map(|_| ()).map_err(|e| e.to_string());
        }
    }
    #[cfg(target_os = "macos")]
    for name in a.mac_names {
        if std::path::Path::new(&format!("/Applications/{name}.app")).exists() {
            return Command::new("open").args(["-a", name]).spawn().map(|_| ()).map_err(|e| e.to_string());
        }
    }
    let _ = (&a.win_package, &a.win_app_id, &a.mac_names); // unused on some platforms
    url(app, a.url)
}

/// Opens a new terminal window running `program` in the home folder.
fn terminal(program: &str) -> Result<(), String> {
    let home = dirs::home_dir().unwrap_or_default();
    #[cfg(windows)]
    {
        // cmd /k resolves claude.cmd / codex.exe the same way a typed command does.
        if Command::new("wt.exe").arg("-d").arg(&home).args(["cmd", "/k", program]).spawn().is_ok() {
            return Ok(());
        }
        return Command::new("cmd")
            .args(["/c", "start", "", "/D"])
            .arg(&home)
            .args(["cmd", "/k", program])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string());
    }
    #[cfg(target_os = "macos")]
    {
        let _ = home;
        let script = format!("tell application \"Terminal\" to do script \"{program}\"\ntell application \"Terminal\" to activate");
        return Command::new("osascript").args(["-e", &script]).spawn().map(|_| ()).map_err(|e| e.to_string());
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let shell_cmd = format!("{program}; exec bash");
        let tries: [(&str, &[&str]); 6] = [
            ("x-terminal-emulator", &["-e"]),
            ("gnome-terminal", &["--"]),
            ("konsole", &["-e"]),
            ("xfce4-terminal", &["-x"]),
            ("alacritty", &["-e"]),
            ("xterm", &["-e"]),
        ];
        for (term, flag) in tries {
            let ok = Command::new(term).current_dir(&home).args(flag).args(["bash", "-lc", &shell_cmd]).spawn().is_ok();
            if ok {
                return Ok(());
            }
        }
        return Err("No terminal emulator found".into());
    }
}
