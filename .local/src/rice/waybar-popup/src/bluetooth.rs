//! Popup do Bluetooth (via `bluetoothctl`).

use crate::ui::{self, Header, Icon, Row};
use crate::util::{in_background, run};
use gtk::glib;
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

const BT_GLYPH: &str = "\u{f00af}";

fn device_glyph(icon: &str) -> &'static str {
    match icon {
        "audio-headset" | "audio-headphones" => "\u{f02cb}",
        "audio-card" => "\u{f04c3}",
        "input-mouse" => "\u{f037d}",
        "input-keyboard" => "\u{f030c}",
        "input-gaming" => "\u{f02b4}",
        "phone" => "\u{f03f2}",
        "computer" => "\u{f07c0}",
        "input-tablet" => "\u{f04f6}",
        _ => BT_GLYPH,
    }
}

#[derive(Clone)]
struct Device {
    mac: String,
    name: String,
    connected: bool,
    icon: String,
    battery: String,
}

fn bt_info(mac: &str) -> Device {
    let (_, out) = run(&["bluetoothctl", "info", mac], 5);
    let mut info: HashMap<&str, &str> = HashMap::new();
    for line in out.lines() {
        if let Some((k, v)) = line.trim().split_once(": ") {
            info.entry(k).or_insert(v);
        }
    }
    let get = |k: &str| info.get(k).copied().unwrap_or("");
    // "Battery Percentage: 0x55 (85)" -> "85%"
    let battery = match get("Battery Percentage").split_once('(') {
        Some((_, rest)) => format!("{}%", rest.trim_end_matches(')')),
        None => get("Battery Percentage").to_string(),
    };
    let name = [get("Alias"), get("Name")].into_iter().find(|s| !s.is_empty()).unwrap_or(mac);
    Device {
        mac: mac.to_string(),
        name: name.to_string(),
        connected: get("Connected") == "yes",
        icon: get("Icon").to_string(),
        battery,
    }
}

/// (MAC, nome) dos aparelhos; `which` = Some("Paired") só os pareados.
fn bt_devices(which: Option<&str>) -> Vec<(String, String)> {
    let mut cmd = vec!["bluetoothctl", "devices"];
    cmd.extend(which);
    let (_, out) = run(&cmd, 5);
    out.lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, ' ');
            match (parts.next(), parts.next(), parts.next()) {
                (Some("Device"), Some(mac), Some(name)) => Some((mac.to_string(), name.to_string())),
                _ => None,
            }
        })
        .collect()
}

struct BtState {
    powered: bool,
    devices: Vec<Device>,
}

fn bt_state() -> BtState {
    let (_, show) = run(&["bluetoothctl", "show"], 5);
    let powered = show.contains("Powered: yes");
    let mut devices: Vec<Device> = if powered {
        bt_devices(Some("Paired")).iter().map(|(mac, _)| bt_info(mac)).collect()
    } else {
        Vec::new()
    };
    devices.sort_by_key(|d| (!d.connected, d.name.to_lowercase()));
    BtState { powered, devices }
}

struct BluetoothPanel {
    header: Header,
    body: gtk::Box,
    found: gtk::Box,
    scanning: Cell<bool>,
    paired: RefCell<HashSet<String>>,
}

pub fn build() -> gtk::Widget {
    let root = ui::vbox(2);
    let header = Header::with_switch("Bluetooth");
    let body = ui::vbox(2);
    ui::push(&root, &header.root);
    ui::push(&root, &body);

    let panel = Rc::new(BluetoothPanel {
        header,
        body,
        found: ui::vbox(2),
        scanning: Cell::new(false),
        paired: RefCell::new(HashSet::new()),
    });
    let p = panel.clone();
    panel.header.on_toggle(move |on| p.toggle(on));
    panel.load();
    root.upcast()
}

impl BluetoothPanel {
    fn toggle(self: &Rc<Self>, on: bool) {
        let p = self.clone();
        in_background(
            move || run(&["bluetoothctl", "power", if on { "on" } else { "off" }], 10),
            move |_| {
                glib::timeout_add_local_once(Duration::from_millis(600), move || p.load());
            },
        );
    }

    fn load(self: &Rc<Self>) {
        let p = self.clone();
        in_background(bt_state, move |data| p.show_data(data));
    }

    fn show_data(self: &Rc<Self>, data: BtState) {
        self.header.set_active(data.powered);
        ui::clear(&self.body);
        if data.powered {
            *self.paired.borrow_mut() = data.devices.iter().map(|d| d.mac.clone()).collect();
            if !data.devices.is_empty() {
                ui::push(&self.body, &ui::section("Devices"));
            }
            for d in &data.devices {
                ui::push(&self.body, &self.device_row(d).button);
            }
            ui::push(&self.body, &ui::separator());
            ui::push(&self.body, &ui::section("Other Devices"));
            ui::push(&self.body, &self.found);
            if !self.scanning.get() {
                ui::clear(&self.found);
                let scan = ui::text_button("Search for Devices…");
                let p = self.clone();
                scan.connect_clicked(move |_| p.start_scan());
                ui::push(&self.found, &scan);
            }
        }
        self.body.show_all();
    }

    fn device_row(self: &Rc<Self>, d: &Device) -> Row {
        let right = if d.connected { d.battery.as_str() } else { "" };
        let (p, dev) = (self.clone(), d.clone());
        Row::new(Icon::Glyph(device_glyph(&d.icon)), &d.name, right, d.connected, false)
            .on_click(move |row| p.toggle_device(&dev, row))
    }

    fn toggle_device(self: &Rc<Self>, d: &Device, row: &Row) {
        row.set_right(if d.connected { "Disconnecting…" } else { "Connecting…" });
        let action = if d.connected { "disconnect" } else { "connect" };
        let mac = d.mac.clone();
        let (p, row) = (self.clone(), row.clone());
        in_background(
            move || run(&["bluetoothctl", action, mac.as_str()], 20),
            move |(rc, _)| {
                if rc != 0 && action == "connect" {
                    row.set_right("Failed");
                    glib::timeout_add_local_once(Duration::from_millis(1500), move || p.load());
                } else {
                    p.load();
                }
            },
        );
    }

    // procurar e parear
    fn start_scan(self: &Rc<Self>) {
        self.scanning.set(true);
        ui::clear(&self.found);
        ui::push(&self.found, &ui::label("Searching…", "hint"));
        self.found.show_all();

        let p = self.clone();
        in_background(
            || run(&["bluetoothctl", "--timeout", "15", "scan", "on"], 20),
            move |_| {
                p.scanning.set(false);
                p.update_found(true);
            },
        );
        // continua atualizando a lista enquanto procura
        let p = self.clone();
        glib::timeout_add_local(Duration::from_secs(2), move || {
            p.update_found(false);
            if p.scanning.get() {
                glib::ControlFlow::Continue
            } else {
                glib::ControlFlow::Break
            }
        });
    }

    fn update_found(self: &Rc<Self>, last: bool) {
        let paired = self.paired.borrow().clone();
        let p = self.clone();
        in_background(
            move || {
                bt_devices(None)
                    .into_iter()
                    .filter(|(mac, name)| !paired.contains(mac) && name.replace('-', ":") != *mac)
                    .collect::<Vec<_>>()
            },
            move |devs| p.show_found(devs, last),
        );
    }

    fn show_found(self: &Rc<Self>, devs: Vec<(String, String)>, last: bool) {
        if !last && !self.scanning.get() {
            return; // a lista final já foi mostrada
        }
        ui::clear(&self.found);
        if devs.is_empty() {
            let text = if last { "No devices found" } else { "Searching…" };
            ui::push(&self.found, &ui::label(text, "hint"));
        }
        for (mac, name) in devs {
            let p = self.clone();
            let row = Row::new(Icon::Glyph(BT_GLYPH), &name, "", false, false)
                .on_click(move |row| p.pair(&mac, row));
            ui::push(&self.found, &row.button);
        }
        if last {
            let again = ui::text_button("Search Again");
            let p = self.clone();
            again.connect_clicked(move |_| p.start_scan());
            ui::push(&self.found, &again);
        }
        self.found.show_all();
    }

    fn pair(self: &Rc<Self>, mac: &str, row: &Row) {
        row.set_right("Pairing…");
        let mac = mac.to_string();
        let (p, row) = (self.clone(), row.clone());
        in_background(
            move || {
                let (rc, _) = run(&["bluetoothctl", "--agent", "NoInputNoOutput", "pair", mac.as_str()], 30);
                if rc != 0 {
                    return rc;
                }
                run(&["bluetoothctl", "trust", mac.as_str()], 10);
                run(&["bluetoothctl", "connect", mac.as_str()], 20).0
            },
            move |rc| {
                if rc != 0 {
                    row.set_right("Failed");
                }
                p.load();
            },
        );
    }
}
