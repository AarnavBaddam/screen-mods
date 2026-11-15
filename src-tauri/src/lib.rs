mod config;
mod island;
mod launch;
mod util;
mod widgets;

use config::Config;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

#[derive(Default)]
struct AppState {
    config: Mutex<Config>,
    items: Mutex<HashMap<String, Value>>,
    running: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

pub fn config_of(app: &AppHandle) -> Config {
    app.state::<AppState>().config.lock().unwrap().clone()
}

// ---------- widgets ----------

fn items(app: &AppHandle) -> Vec<Value> {
    let cfg = config_of(app);
    let st = app.state::<AppState>();
    let data = st.items.lock().unwrap();
    cfg.widgets
        .iter()
        .filter_map(|id| {
            let def = widgets::def(id)?;
            let mut o = Map::new();
            o.insert("id".into(), json!(id));
            o.insert("title".into(), json!(def.title));
            o.insert("inStrip".into(), json!(!def.panel_only && !cfg.hidden_in_strip.contains(id)));
            if let Some(Value::Object(fields)) = data.get(id) {
                o.extend(fields.clone());
            }
            Some(Value::Object(o))
        })
        .collect()
}

fn broadcast(app: &AppHandle) {
    let _ = app.emit("update", items(app));
}

fn start_widget(app: AppHandle, id: String, stop: Arc<AtomicBool>) {
    let Some(def) = widgets::def(&id) else { return };
    std::thread::spawn(move || {
        while !stop.load(Relaxed) {
            // One failing widget never blocks the others: errors become that widget's state.
            let v = widgets::fetch(&id).unwrap_or_else(|e| json!({ "error": e }));
            if stop.load(Relaxed) {
                break;
            }
            app.state::<AppState>().items.lock().unwrap().insert(id.clone(), v);
            broadcast(&app);
            let until = Instant::now() + Duration::from_secs(def.interval_secs);
            while Instant::now() < until && !stop.load(Relaxed) {
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    });
}

/// Start newly enabled widgets, stop removed ones, leave the rest running.
fn sync_widgets(app: &AppHandle) {
    let cfg = config_of(app);
    let st = app.state::<AppState>();
    let mut running = st.running.lock().unwrap();
    running.retain(|id, stop| {
        let keep = cfg.widgets.contains(id);
        if !keep {
            stop.store(true, Relaxed);
            st.items.lock().unwrap().remove(id);
        }
        keep
    });
    for id in &cfg.widgets {
        if !running.contains_key(id) {
            let stop = Arc::new(AtomicBool::new(false));
            running.insert(id.clone(), stop.clone());
            start_widget(app.clone(), id.clone(), stop);
        }
    }
    drop(running);
    broadcast(app);
}

fn reload_widgets(app: &AppHandle) {
    let st = app.state::<AppState>();
    for (_, stop) in st.running.lock().unwrap().drain() {
        stop.store(true, Relaxed);
    }
    st.items.lock().unwrap().clear();
    sync_widgets(app);
}

// ---------- commands ----------

#[tauri::command]
fn get_items(app: AppHandle) -> Vec<Value> {
    items(&app)
}

#[tauri::command]
fn get_island_config(app: AppHandle) -> Value {
    island::island_config(&app, &config_of(&app))
}

#[tauri::command]
fn get_settings(app: AppHandle) -> Value {
    let cfg = config_of(&app);
    let data = app.state::<AppState>().items.lock().unwrap().clone();
    let primary = app.primary_monitor().ok().flatten().and_then(|m| m.name().cloned());
    let displays: Vec<Value> = app
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let s = m.size();
            json!({
                "id": m.name(),
                "label": format!("Display {} · {}×{}", i + 1, s.width, s.height),
                "primary": m.name().cloned() == primary,
                "width": s.width as f64 / m.scale_factor(), // CSS px, matches the offset slider
            })
        })
        .collect();
    let widget_info: Vec<Value> = widgets::ALL
        .iter()
        .map(|d| {
            let item = data.get(d.id);
            let status = match item {
                None => "idle",
                Some(v) if v.get("error").is_some() => "error",
                Some(_) => "ok",
            };
            json!({
                "id": d.id, "title": d.title, "panelOnly": d.panel_only, "needs": d.needs,
                "status": status, "message": item.and_then(|v| v.get("error")).cloned(),
                "strip": item.and_then(|v| v.get("strip")).cloned(),
            })
        })
        .collect();
    json!({
        "config": cfg,
        "widgets": widget_info,
        "displays": displays,
        "launchers": launch::TARGETS.iter().map(|(id, label)| json!({ "id": id, "label": label })).collect::<Vec<_>>(),
        "autostart": app.autolaunch().is_enabled().unwrap_or(false),
        "platform": std::env::consts::OS,
        "barHeight": island::bar_height(&app, &cfg),
    })
}

#[tauri::command]
fn save_settings(app: AppHandle, config: Config) -> Result<(), String> {
    let cfg = config::sanitize(config);
    config::save(&cfg).map_err(|e| format!("Could not save settings: {e}"))?;
    *app.state::<AppState>().config.lock().unwrap() = cfg.clone();
    let _ = app.emit("island-config", island::island_config(&app, &cfg));
    island::place(&app);
    sync_widgets(&app);
    Ok(())
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let al = app.autolaunch();
    if enabled { al.enable() } else { al.disable() }.map_err(|e| e.to_string())
}

#[tauri::command]
fn report_layout(app: AppHandle, layout: island::Layout) {
    island::set_layout(&app, layout);
}

#[tauri::command]
fn open_target(app: AppHandle, id: String) -> Result<(), String> {
    launch::open(&app, &id)
}

/// Links from GitHub data (repos, PRs, the day view). Only github.com is allowed.
#[tauri::command]
fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/") {
        return Err("Only github.com links can be opened".into());
    }
    launch::url(&app, &url)
}

#[tauri::command]
async fn github_calendar(year: Option<i32>) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || widgets::github::calendar(year)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn github_day(date: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || widgets::github::day(&date)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    show_settings(&app);
}

// ---------- windows ----------

fn show_settings(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let _ = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
        .title("Screen Mods Settings")
        .theme(Some(tauri::Theme::Dark))
        .background_color(tauri::webview::Color(17, 17, 19, 255)) // no white flash before the page paints
        .inner_size(880.0, 720.0)
        .min_inner_size(620.0, 480.0)
        .center()
        .build();
}

fn build_island(app: &AppHandle) -> tauri::Result<()> {
    let win = WebviewWindowBuilder::new(app, "island", WebviewUrl::App("index.html".into()))
        .title("Screen Mods")
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .focused(false)
        .focusable(false)
        .visible(false)
        .visible_on_all_workspaces(true)
        .inner_size(400.0, 120.0)
        .build()?;
    win.set_ignore_cursor_events(true)?; // collapsed = click-through
    Ok(())
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?,
            &MenuItem::with_id(app, "reload", "Reload widgets", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit Screen Mods", true, None::<&str>)?,
        ],
    )?;
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Screen Mods")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "settings" => show_settings(app),
            "reload" => reload_widgets(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                show_settings(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub fn run() {
    util::widen_path();
    tauri::Builder::default()
        // Launching the app again while it runs opens Settings instead of a second bar.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_settings(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_opener::init())
        .manage(AppState { config: Mutex::new(config::load()), ..Default::default() })
        .invoke_handler(tauri::generate_handler![
            get_items, get_island_config, get_settings, save_settings, set_autostart, report_layout,
            open_target, open_link, github_calendar, github_day, open_settings
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory); // no Dock icon
            let handle = app.handle().clone();
            build_island(&handle)?;
            build_tray(&handle)?;
            island::spawn_loops(handle.clone());
            sync_widgets(&handle);
            Ok(())
        })
        // Closing Settings must not quit the app; only the tray's Quit does.
        .run(tauri::generate_context!())
        .expect("error while running Screen Mods");
}
