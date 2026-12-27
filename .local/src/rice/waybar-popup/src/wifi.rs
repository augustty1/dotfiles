//! Popup do Wi-Fi (NetworkManager via `nmcli`).

use crate::ui::{self, Header, Icon, Row};
use crate::util::{in_background, refresh_bar, run, split_terse};
use gtk::gdk::prelude::GdkPixbufExt;
use gtk::prelude::*;
use gtk::{gdk, gdk_pixbuf, glib};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

/// Sinal que atualiza o ícone do Wi-Fi na barra (ver config.jsonc).
const SIGNAL_WIFI: i32 = 8;
/// Cadeado (rede com senha).
const LOCK: &str = "\u{f033e}";

/// Ícone de Wi-Fi em arcos, como o do Mac: os arcos acendem conforme o sinal.
fn wifi_icon(signal: i32, active: bool) -> gtk::Image {
    let (a1, a2, a3) = if signal >= 60 {
        ("1", "1", "1")
    } else if signal >= 30 {
        ("1", "1", "0.3")
    } else {
        ("1", "0.3", "0.3")
    };
    let c = if active { "#FFFBEF" } else { "#5C6A72" };
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 19 14">
<path d="M9.5 13 L7.24 10.74 A3.2 3.2 0 0 1 11.76 10.74 Z" fill="{c}" fill-opacity="{a1}" stroke="{c}" stroke-opacity="{a1}" stroke-width="1.4" stroke-linejoin="round"/>
<path d="M5.04 8.54 A6.3 6.3 0 0 1 13.96 8.54" fill="none" stroke="{c}" stroke-opacity="{a2}" stroke-width="2.1" stroke-linecap="round"/>
<path d="M2.6 6.1 A9.75 9.75 0 0 1 16.4 6.1" fill="none" stroke="{c}" stroke-opacity="{a3}" stroke-width="2.1" stroke-linecap="round"/>
</svg>"##
    );

    let scale = gdk::Display::default()
        .and_then(|d| d.monitor(0))
        .map(|m| m.scale_factor())
        .unwrap_or(1);
    let (w, h) = (16, 12);
    let Ok(loader) = gdk_pixbuf::PixbufLoader::with_type("svg") else {
        return gtk::Image::new();
    };
    loader.set_size(w * scale, h * scale);
    if loader.write(svg.as_bytes()).is_err() || loader.close().is_err() {
        return gtk::Image::new();
    }
    match loader.pixbuf().and_then(|p| p.create_surface(scale, None::<&gdk::Window>)) {
        Some(surface) => gtk::Image::from_surface(Some(&surface)),
        None => gtk::Image::new(),
    }
}

#[derive(Clone)]
struct Net {
    ssid: String,
    signal: i32,
    in_use: bool,
    secure: bool,
    known: bool,
}

struct WifiData {
    enabled: bool,
    networks: Vec<Net>,
}

fn wifi_scan(rescan: bool) -> WifiData {
    let (_, radio) = run(&["nmcli", "-t", "-f", "WIFI", "radio"], 30);
    if radio.trim() != "enabled" {
        return WifiData { enabled: false, networks: Vec::new() };
    }
    let (_, saved) = run(&["nmcli", "-t", "-f", "NAME,TYPE", "connection", "show"], 30);
    let known: HashSet<String> = saved
        .lines()
        .filter(|l| l.ends_with(":802-11-wireless"))
        .map(|l| split_terse(l).swap_remove(0))
        .collect();
    let (_, out) = run(
        &[
            "nmcli", "-t", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "device", "wifi", "list",
            "--rescan", if rescan { "yes" } else { "no" },
        ],
        25,
    );

    // a mesma rede aparece uma vez por antena: fica a que está em uso ou a de sinal mais forte
    let mut nets: Vec<Net> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for line in out.lines() {
        let f = split_terse(line);
        if f.len() < 4 || f[1].is_empty() {
            continue;
        }
        let in_use = f[0] == "*";
        let ssid = f[1].clone();
        let signal: i32 = f[2].parse().unwrap_or(0);
        let current = index.get(&ssid).map(|&i| (i, nets[i].signal, nets[i].in_use));
        let replace = match current {
            None => true,
            Some((_, cur_signal, cur_in_use)) => in_use || (signal > cur_signal && !cur_in_use),
        };
        if !replace {
            continue;
        }
        let net = Net {
            in_use: in_use || current.is_some_and(|(_, _, cur_in_use)| cur_in_use),
            secure: !f[3].is_empty() && f[3] != "--",
            known: known.contains(&ssid),
            signal,
            ssid: ssid.clone(),
        };
        match current {
            Some((i, _, _)) => nets[i] = net,
            None => {
                index.insert(ssid, nets.len());
                nets.push(net);
            }
        }
    }
    nets.sort_by_key(|n| (!n.in_use, !n.known, -n.signal));
    WifiData { enabled: true, networks: nets }
}

struct WifiPanel {
    header: Header,
    body: gtk::Box,
    typing: Cell<bool>, // há uma senha sendo digitada: não redesenhar a lista
    scanning: Cell<bool>,
}

pub fn build() -> gtk::Widget {
    let root = ui::vbox(2);
    let header = Header::with_switch("Wi-Fi");
    let body = ui::vbox(2);
    ui::push(&root, &header.root);
    ui::push(&root, &body);
    ui::push(&root, &ui::separator());
    ui::push(&root, &ui::footer("Network Settings…", &["foot", "-T", "Network", "-e", "nmtui"]));

    let panel = Rc::new(WifiPanel { header, body, typing: Cell::new(false), scanning: Cell::new(false) });
    let p = panel.clone();
    panel.header.on_toggle(move |on| p.toggle(on));
    panel.load(false);
    panel.load(true);
    root.upcast()
}

impl WifiPanel {
    fn toggle(self: &Rc<Self>, on: bool) {
        ui::clear(&self.body);
        ui::push(&self.body, &ui::label(if on { "Turning on…" } else { "Turning off…" }, "hint"));
        self.body.show_all();

        let p = self.clone();
        in_background(
            move || run(&["nmcli", "radio", "wifi", if on { "on" } else { "off" }], 30),
            move |_| {
                refresh_bar(SIGNAL_WIFI);
                let wait = Duration::from_millis(if on { 2500 } else { 300 });
                glib::timeout_add_local_once(wait, move || p.load(on));
            },
        );
    }

    fn load(self: &Rc<Self>, rescan: bool) {
        if rescan {
            self.scanning.set(true);
        }
        let p = self.clone();
        in_background(move || wifi_scan(rescan), move |data| p.show_data(data, rescan));
    }

    fn show_data(self: &Rc<Self>, data: WifiData, rescanned: bool) {
        if rescanned {
            self.scanning.set(false);
        }
        if self.typing.get() {
            return;
        }
        self.header.set_active(data.enabled);
        ui::clear(&self.body);
        if !data.enabled {
            self.body.show_all();
            return;
        }
        let nets = &data.networks;

        if let Some(n) = nets.iter().find(|n| n.in_use) {
            let icon = Icon::Widget(wifi_icon(n.signal, true).upcast());
            ui::push(&self.body, &Row::new(icon, &n.ssid, "", true, true).button);
        }

        let lists = ui::vbox(2);
        let known: Vec<&Net> = nets.iter().filter(|n| n.known && !n.in_use).collect();
        if !known.is_empty() {
            ui::push(&lists, &ui::section("Known Networks"));
            for n in known {
                ui::push(&lists, &self.network_row(n));
            }
        }
        let scanning = if self.scanning.get() { "   ·  scanning…" } else { "" };
        ui::push(&lists, &ui::section(&format!("Other Networks{scanning}")));
        for n in nets.iter().filter(|n| !n.known && !n.in_use) {
            ui::push(&lists, &self.network_row(n));
        }
        if nets.is_empty() && !self.scanning.get() {
            ui::push(&lists, &ui::label("No networks found", "hint"));
        }
        ui::push(&self.body, &ui::scrolled(&lists));
        self.body.show_all();
    }

    fn network_row(self: &Rc<Self>, n: &Net) -> gtk::Box {
        let holder = ui::vbox(0);
        let icon = Icon::Widget(wifi_icon(n.signal, false).upcast());
        let (p, net, h) = (self.clone(), n.clone(), holder.clone());
        let row = Row::new(icon, &n.ssid, if n.secure { LOCK } else { "" }, false, false)
            .on_click(move |row| p.clicked(&net, &h, row));
        ui::push(&holder, &row.button);
        holder
    }

    fn clicked(self: &Rc<Self>, n: &Net, holder: &gtk::Box, row: &Row) {
        if n.known || !n.secure {
            self.connect_to(n, None, row, None);
        } else {
            self.ask_password(n, holder, row);
        }
    }

    fn ask_password(self: &Rc<Self>, n: &Net, holder: &gtk::Box, row: &Row) {
        if holder.children().len() > 1 {
            return;
        }
        self.typing.set(true);
        let form = ui::vbox(6);
        ui::add_class(&form, "password-box");
        let entry = gtk::Entry::new();
        entry.set_visibility(false);
        entry.set_placeholder_text(Some("Password"));
        entry.set_input_purpose(gtk::InputPurpose::Password);
        let error = ui::label("", "error");
        let buttons = ui::hbox(6);
        buttons.set_halign(gtk::Align::End);
        let cancel = gtk::Button::with_label("Cancel");
        ui::add_class(&cancel, "btn");
        let ok = gtk::Button::with_label("Join");
        ui::add_class(&ok, "btn accent");
        ui::push(&buttons, &cancel);
        ui::push(&buttons, &ok);
        ui::push(&form, &entry);
        ui::push(&form, &error);
        ui::push(&form, &buttons);
        ui::push(holder, &form);
        holder.show_all();
        error.hide();

        let submit = {
            let (p, n, row, entry, form, error) =
                (self.clone(), n.clone(), row.clone(), entry.clone(), form.clone(), error.clone());
            Rc::new(move || {
                let password = entry.text().to_string();
                if !password.is_empty() {
                    p.connect_to(&n, Some(password), &row, Some((form.clone(), error.clone())));
                }
            })
        };
        let s = submit.clone();
        entry.connect_activate(move |_| s());
        ok.connect_clicked(move |_| submit());
        let (p, h, f) = (self.clone(), holder.clone(), form.clone());
        cancel.connect_clicked(move |_| {
            h.remove(&f);
            p.typing.set(false);
        });
        entry.grab_focus();
    }

    fn connect_to(
        self: &Rc<Self>,
        n: &Net,
        password: Option<String>,
        row: &Row,
        form: Option<(gtk::Box, gtk::Label)>,
    ) {
        row.set_right("Connecting…");
        if let Some((f, _)) = &form {
            f.set_sensitive(false);
        }
        let (ssid, known, secure) = (n.ssid.clone(), n.known, n.secure);
        let (p, row) = (self.clone(), row.clone());

        in_background(
            move || {
                if known {
                    return run(&["nmcli", "connection", "up", "id", ssid.as_str()], 45).0;
                }
                let mut cmd = vec!["nmcli", "device", "wifi", "connect", ssid.as_str()];
                if let Some(pw) = &password {
                    cmd.extend(["password", pw.as_str()]);
                }
                let (rc, _) = run(&cmd, 45);
                if rc != 0 {
                    // não deixar salvo um perfil com a senha errada
                    run(&["nmcli", "connection", "delete", "id", ssid.as_str()], 30);
                }
                rc
            },
            move |rc| {
                refresh_bar(SIGNAL_WIFI);
                if rc == 0 {
                    p.typing.set(false);
                    p.load(false);
                    return;
                }
                row.set_right(if secure { LOCK } else { "" });
                match form {
                    Some((f, error)) => {
                        f.set_sensitive(true);
                        error.set_text("Incorrect password or connection failed");
                        error.show();
                    }
                    None => row.set_right("Failed"),
                }
            },
        );
    }
}
