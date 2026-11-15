//! The island window: the bar/pill when collapsed, the panel when open.
//! Collapsed, the whole window ignores the mouse so it never blocks clicks (e.g. browser tabs);
//! hover is detected by polling the cursor against the rects the page reports.

use crate::config::Config;
use serde::Deserialize;
use serde_json::json;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize};

#[derive(Deserialize, Clone, Copy, Default, Debug)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// CSS px, reported by the page: window size plus the hover rect for each state.
#[derive(Deserialize, Clone, Copy, Default, Debug)]
pub struct Layout {
    pub width: f64,
    pub height: f64,
    pub collapsed: Rect,
    pub expanded: Rect,
}

#[derive(Default)]
struct State {
    layout: Layout,
    open: bool,
    enter_at: Option<Instant>,
    leave_at: Option<Instant>,
    last_bounds: Option<(i32, i32, u32, u32)>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| Mutex::new(State::default()));

const LEAVE_GRACE: Duration = Duration::from_millis(250);
// The notch sits where the cursor passes on its way to browser tabs: require a short dwell.
const NOTCH_DWELL: Duration = Duration::from_millis(140);

pub fn set_layout(app: &AppHandle, layout: Layout) {
    STATE.lock().unwrap().layout = layout;
    place(app);
}

pub fn monitor(app: &AppHandle, cfg: &Config) -> Option<Monitor> {
    let all = app.available_monitors().ok()?;
    cfg.display
        .as_ref()
        .and_then(|name| all.iter().find(|m| m.name() == Some(name)).cloned())
        .or_else(|| app.primary_monitor().ok().flatten())
        .or_else(|| all.into_iter().next())
}

/// Height (CSS px) of the row the strip sits in: the real taskbar on Windows/Linux,
/// a fixed row above the Dock on macOS.
pub fn bar_height(app: &AppHandle, cfg: &Config) -> f64 {
    if cfg!(target_os = "macos") {
        return 40.0;
    }
    let Some(m) = monitor(app, cfg) else { return 48.0 };
    let (size, wa) = (m.size(), m.work_area());
    let tb = size.height as f64 - wa.size.height as f64;
    // shortcut: assumes the taskbar is at the bottom; side or top taskbars get the 48px default row.
    if tb > 0.0 && wa.position.y == m.position().y {
        tb / m.scale_factor()
    } else {
        48.0
    }
}

pub fn island_config(app: &AppHandle, cfg: &Config) -> serde_json::Value {
    let launchers: Vec<_> = cfg
        .launchers
        .iter()
        .filter_map(|id| crate::launch::TARGETS.iter().find(|(t, _)| t == id))
        .map(|(id, label)| json!({ "id": id, "label": label }))
        .collect();
    json!({
        "position": cfg.position,
        "barHeight": bar_height(app, cfg),
        "platform": std::env::consts::OS,
        "launchers": launchers,
    })
}

pub fn place(app: &AppHandle) {
    let cfg = crate::config_of(app);
    let (Some(win), Some(m)) = (app.get_webview_window("island"), monitor(app, &cfg)) else { return };
    let mut s = STATE.lock().unwrap();
    if s.layout.width <= 0.0 {
        return;
    }
    let scale = m.scale_factor();
    let (mp, ms, wa) = (*m.position(), *m.size(), *m.work_area());
    let w = (s.layout.width * scale).round() as i32;
    let h = (s.layout.height * scale).round() as i32;
    let off = (cfg.offset as f64 * scale).round() as i32;
    let x = match cfg.position.as_str() {
        "top-center" => mp.x + (ms.width as i32 - w) / 2,
        "taskbar-left" => mp.x + off,
        _ => mp.x + ms.width as i32 - w - off,
    }
    .clamp(mp.x, (mp.x + ms.width as i32 - w).max(mp.x));
    let y = if cfg.position == "top-center" {
        // macOS keeps the menu bar above every app window, so hang just below it.
        if cfg!(target_os = "macos") { wa.position.y } else { mp.y }
    } else if cfg!(target_os = "macos") {
        wa.position.y + wa.size.height as i32 - h // above the Dock
    } else {
        mp.y + ms.height as i32 - h // bottom row overlaps the taskbar
    };
    let bounds = (x, y, w as u32, h as u32);
    if s.last_bounds != Some(bounds) {
        let _ = win.set_size(PhysicalSize::new(w as u32, h as u32));
        let _ = win.set_position(PhysicalPosition::new(x, y));
        s.last_bounds = Some(bounds);
    }
    if !win.is_visible().unwrap_or(true) {
        let _ = win.show();
    }
}

fn set_open(app: &AppHandle, s: &mut State, open: bool) {
    s.open = open;
    s.enter_at = None;
    s.leave_at = None;
    if let Some(win) = app.get_webview_window("island") {
        let _ = win.set_ignore_cursor_events(!open);
    }
    let _ = app.emit("island", open);
}

/// Polls the cursor and opens/closes the island. Also keeps it above the taskbar.
pub fn spawn_loops(app: AppHandle) {
    let a = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(50));
        let Some(win) = a.get_webview_window("island") else { continue };
        let (Ok(c), Ok(p), Ok(scale)) = (a.cursor_position(), win.outer_position(), win.scale_factor()) else { continue };
        let notch = crate::config_of(&a).position == "top-center";
        let mut s = STATE.lock().unwrap();
        let r = if s.open { s.layout.expanded } else { s.layout.collapsed };
        let (left, top) = (p.x as f64 + r.x * scale, p.y as f64 + r.y * scale);
        let inside = c.x >= left && c.x < left + r.w * scale && c.y >= top && c.y < top + r.h * scale;
        let now = Instant::now();
        if inside {
            s.leave_at = None;
            if !s.open {
                let since = *s.enter_at.get_or_insert(now);
                if !notch || now - since >= NOTCH_DWELL {
                    set_open(&a, &mut s, true);
                }
            }
        } else {
            s.enter_at = None;
            if s.open {
                let since = *s.leave_at.get_or_insert(now);
                if now - since >= LEAVE_GRACE {
                    set_open(&a, &mut s, false);
                }
            }
        }
    });

    std::thread::spawn(move || {
        let mut tick = 0u32;
        loop {
            std::thread::sleep(Duration::from_millis(250));
            if let Some(win) = app.get_webview_window("island") {
                raise(&win);
            }
            tick += 1;
            if tick % 8 == 0 {
                place(&app); // follows monitor and taskbar changes; no-op when nothing moved
            }
        }
    });
}

/// The Windows taskbar is itself topmost and jumps above us whenever it's clicked.
/// set_always_on_top(true) is a no-op once the flag is set, so re-insert at the top of
/// the topmost band directly, without activating or moving the window.
#[cfg(windows)]
fn raise(win: &tauri::WebviewWindow) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE,
    };
    if let Ok(h) = win.hwnd() {
        // SAFETY: h is this window's live HWND; the flags change only its z-order.
        unsafe {
            SetWindowPos(h.0 as _, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
        }
    }
}

#[cfg(not(windows))]
fn raise(win: &tauri::WebviewWindow) {
    let _ = win.set_always_on_top(true);
}
