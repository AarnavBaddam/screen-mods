use serde_json::{json, Value};
use std::sync::{LazyLock, Mutex};
use sysinfo::System;

// Kept between polls: CPU usage is the delta since the previous refresh.
static SYS: LazyLock<Option<Mutex<System>>> = LazyLock::new(|| System::new().ok().map(Mutex::new));

pub fn fetch() -> Result<Value, String> {
    let sys = SYS.as_ref().ok_or("System stats are not available on this OS")?;
    let mut s = sys.lock().map_err(|e| e.to_string())?;
    s.refresh_cpu_usage();
    s.refresh_memory();
    let cpu = s.global_cpu_usage().round() as i64;
    let (used, total) = (s.used_memory(), s.total_memory().max(1));
    let ram = (used as f64 / total as f64 * 100.0).round() as i64;
    let gb = |b: u64| format!("{:.1}", b as f64 / 1024f64.powi(3));
    Ok(json!({
        "strip": format!("CPU {cpu}% · RAM {ram}%"),
        "pct": cpu.max(ram),
        "panel": [
            { "label": "CPU", "pct": cpu },
            { "label": "RAM", "pct": ram, "sub": format!("{} / {} GB", gb(used), gb(total)) },
        ],
    }))
}
