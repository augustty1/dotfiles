//! Popup da bateria (lido direto de /sys/class/power_supply).

use crate::ui::{self, Header};
use crate::util::read_sys;
use gtk::prelude::*;

const SUPPLY: &str = "/sys/class/power_supply";

struct Battery {
    cap: i64,
    status: String,
    plugged: bool,
    hours: Option<f64>,
    health: Option<i64>,
    cycles: Option<i64>,
    limit: Option<i64>,
}

/// Como o `a or b` do Python: zero ou ausente passa para o próximo.
fn or(a: Option<i64>, b: Option<i64>) -> Option<i64> {
    match a {
        Some(v) if v != 0 => Some(v),
        _ => b,
    }
}

fn battery_state() -> Option<Battery> {
    let mut supplies: Vec<String> = std::fs::read_dir(SUPPLY)
        .ok()?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    supplies.sort();
    let b = format!("{SUPPLY}/{}", supplies.iter().find(|d| d.starts_with("BAT"))?);

    let num = |name: &str| read_sys(format!("{b}/{name}")).and_then(|v| v.parse::<i64>().ok());
    let cap = num("capacity").unwrap_or(0);
    let status = read_sys(format!("{b}/status")).unwrap_or_else(|| "Unknown".into());
    let plugged = supplies
        .iter()
        .filter(|d| d.starts_with("AC") || d.starts_with("ADP"))
        .any(|d| read_sys(format!("{SUPPLY}/{d}/online")).as_deref() == Some("1"));

    let now = or(num("energy_now"), num("charge_now"));
    let full = or(num("energy_full"), num("charge_full"));
    let design = or(num("energy_full_design"), num("charge_full_design"));
    let rate = or(num("power_now"), num("current_now")).unwrap_or(0).abs();

    let mut hours = None;
    if let (true, Some(now), Some(full)) = (rate > 0, now, full.filter(|&f| f != 0)) {
        hours = match status.as_str() {
            "Discharging" => Some(now as f64 / rate as f64),
            "Charging" => Some((full - now) as f64 / rate as f64),
            _ => None,
        };
    }
    let health = match (full, design) {
        (Some(f), Some(d)) if f != 0 && d != 0 => Some((100.0 * f as f64 / d as f64).round() as i64),
        _ => None,
    };
    Some(Battery {
        cap,
        status,
        plugged,
        hours,
        health,
        cycles: num("cycle_count"),
        limit: num("charge_control_end_threshold"),
    })
}

fn fmt_hours(h: f64) -> String {
    let total = (h * 60.0).round() as i64;
    if total >= 60 {
        format!("{}h {:02}m", total / 60, total % 60)
    } else {
        format!("{total} min")
    }
}

fn info(key: &str, value: &str) -> gtk::Box {
    let row = ui::hbox(8);
    ui::add_class(&row, "info");
    row.pack_start(&ui::label(key, "info-key"), true, true, 0);
    row.pack_end(&ui::label_x(value, "info-value", 1.0), false, false, 0);
    row
}

pub fn build() -> gtk::Widget {
    let root = ui::vbox(2);
    let Some(st) = battery_state() else {
        ui::push(&root, &Header::with_text("Battery", "—").root);
        ui::push(&root, &ui::label("No battery found", "hint"));
        return root.upcast();
    };

    ui::push(&root, &Header::with_text("Battery", &format!("{}%", st.cap)).root);
    let bar = gtk::ProgressBar::new();
    ui::add_class(&bar, "battery-bar");
    bar.set_fraction(st.cap as f64 / 100.0);
    if st.cap <= 10 && !st.plugged {
        ui::add_class(&bar, "low");
    }
    ui::push(&root, &bar);

    let source = if st.plugged { "Power Adapter" } else { "Battery" };
    ui::push(&root, &info("Power Source", source));
    let full = st.status == "Full";
    if full || (st.plugged && st.status == "Not charging") {
        ui::push(&root, &info("Status", if full { "Fully Charged" } else { "Not Charging" }));
    } else if let Some(h) = st.hours.filter(|&h| h > 0.0 && h < 48.0) {
        let key = if st.status == "Discharging" { "Time Remaining" } else { "Time to Full" };
        ui::push(&root, &info(key, &fmt_hours(h)));
    }
    if let Some(health) = st.health.filter(|&h| h != 0) {
        ui::push(&root, &ui::separator());
        ui::push(&root, &info("Battery Health", &format!("{health}%")));
    }
    if let Some(cycles) = st.cycles.filter(|&c| c != 0) {
        ui::push(&root, &info("Cycle Count", &cycles.to_string()));
    }
    if let Some(limit) = st.limit.filter(|&l| l != 0 && l < 100) {
        ui::push(&root, &info("Charge Limit", &format!("{limit}%")));
    }
    root.upcast()
}
