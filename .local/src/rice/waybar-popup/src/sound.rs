//! Popup do som: volume e saída padrão (via `pactl`).

use crate::ui::{self, Header, Icon, Row};
use crate::util::{in_background, run, spawn};
use gtk::glib;
use gtk::prelude::*;
use serde_json::Value;
use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;
use std::time::Duration;

const HEADPHONES: &str = "\u{f02cb}";
const MONITOR: &str = "\u{f0379}";
const SPEAKER: &str = "\u{f04c3}";

fn volume_glyph(vol: i32, muted: bool) -> &'static str {
    if muted || vol == 0 {
        "\u{f0581}"
    } else if vol < 34 {
        "\u{f057f}"
    } else if vol < 67 {
        "\u{f0580}"
    } else {
        "\u{f057e}"
    }
}

/// Texto de um campo do JSON ("" se não existir).
fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn first_nonempty<'a>(options: &[&'a str]) -> &'a str {
    options.iter().copied().find(|s| !s.is_empty()).unwrap_or("")
}

fn sink_label(s: &Value) -> String {
    let p = &s["properties"];
    let description = first_nonempty(&[text(s, "description"), text(s, "name")]);
    if text(p, "device.bus") == "bluetooth" {
        return description.to_string();
    }
    let profile = match first_nonempty(&[text(p, "device.profile.description"), description]) {
        "Speaker" | "Speaker + Headphones" => "Internal Speakers",
        other => other,
    };
    profile.replace(" Output", "")
}

fn sink_glyph(s: &Value) -> &'static str {
    let p = &s["properties"];
    let icon = format!("{}{}", text(p, "device.icon_name"), text(p, "device.form_factor"));
    if text(p, "device.bus") == "bluetooth" || icon.contains("head") {
        HEADPHONES
    } else if icon.contains("video") || text(s, "name").contains("HDMI") {
        MONITOR
    } else {
        SPEAKER
    }
}

struct Sink {
    name: String,
    label: String,
    glyph: &'static str,
}

struct SoundState {
    sinks: Vec<Sink>,
    default: String,
    volume: i32,
    muted: bool,
}

fn sound_state() -> SoundState {
    let (_, out) = run(&["pactl", "-f", "json", "list", "sinks"], 5);
    let sinks: Vec<Value> = match serde_json::from_str(&out) {
        Ok(Value::Array(list)) => list,
        _ => Vec::new(),
    };
    let default = run(&["pactl", "get-default-sink"], 5).1.trim().to_string();

    let mut state = SoundState { sinks: Vec::new(), default, volume: 0, muted: false };
    for s in &sinks {
        let name = text(s, "name");
        if name == state.default {
            let percents: Vec<i32> = s["volume"]
                .as_object()
                .map(|channels| {
                    channels
                        .values()
                        .filter_map(|c| c.get("value_percent")?.as_str()?.trim_end_matches('%').parse().ok())
                        .collect()
                })
                .unwrap_or_default();
            if !percents.is_empty() {
                state.volume = (percents.iter().sum::<i32>() as f64 / percents.len() as f64).round() as i32;
            }
            state.muted = s["mute"].as_bool().unwrap_or(false);
        }
        let ports = s["ports"].as_array().map(Vec::as_slice).unwrap_or_default();
        let unplugged = !ports.is_empty() && ports.iter().all(|pt| text(pt, "availability") == "not available");
        if unplugged && name != state.default {
            continue; // ex.: HDMI sem nada ligado
        }
        state.sinks.push(Sink { name: name.to_string(), label: sink_label(s), glyph: sink_glyph(s) });
    }
    state
}

struct SoundPanel {
    scale: gtk::Scale,
    scale_handler: OnceCell<glib::SignalHandlerId>,
    mute_label: gtk::Label,
    outputs: gtk::Box,
    muted: Cell<bool>,
    pending: RefCell<Option<glib::SourceId>>,
}

pub fn build() -> gtk::Widget {
    let root = ui::vbox(2);
    ui::push(&root, &Header::plain("Sound").root);

    let slider_row = ui::hbox(10);
    ui::add_class(&slider_row, "slider-row");
    let mute_btn = gtk::Button::new();
    ui::add_class(&mute_btn, "glyph-btn");
    let mute_label = ui::label_x(volume_glyph(100, false), "glyph", 0.5);
    mute_btn.add(&mute_label);
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
    scale.set_draw_value(false);
    scale.set_hexpand(true);
    slider_row.pack_start(&mute_btn, false, false, 0);
    slider_row.pack_start(&scale, true, true, 0);
    ui::push(&root, &slider_row);

    ui::push(&root, &ui::separator());
    ui::push(&root, &ui::section("Output"));
    let outputs = ui::vbox(2);
    ui::push(&root, &outputs);
    ui::push(&root, &ui::separator());
    ui::push(&root, &ui::footer("Sound Settings…", &["pavucontrol"]));

    let panel = Rc::new(SoundPanel {
        scale,
        scale_handler: OnceCell::new(),
        mute_label,
        outputs,
        muted: Cell::new(false),
        pending: RefCell::new(None),
    });
    let p = panel.clone();
    let id = panel.scale.connect_value_changed(move |s| p.volume_changed(s));
    let _ = panel.scale_handler.set(id);
    let p = panel.clone();
    mute_btn.connect_clicked(move |_| p.toggle_mute());
    panel.load();
    root.upcast()
}

impl SoundPanel {
    fn load(self: &Rc<Self>) {
        let p = self.clone();
        in_background(sound_state, move |st| p.show_data(st));
    }

    fn show_data(self: &Rc<Self>, st: SoundState) {
        self.muted.set(st.muted);
        if let Some(id) = self.scale_handler.get() {
            self.scale.block_signal(id);
            self.scale.set_value(st.volume as f64);
            self.scale.unblock_signal(id);
        }
        self.mute_label.set_text(volume_glyph(st.volume, st.muted));
        ui::clear(&self.outputs);
        for s in st.sinks {
            let is_default = s.name == st.default;
            let p = self.clone();
            let row = Row::new(Icon::Glyph(s.glyph), &s.label, "", is_default, false)
                .on_click(move |_| p.set_default(&s.name));
            ui::push(&self.outputs, &row.button);
        }
        self.outputs.show_all();
    }

    fn volume_changed(self: &Rc<Self>, scale: &gtk::Scale) {
        let vol = scale.value() as i32;
        self.mute_label.set_text(volume_glyph(vol, false));
        // junta vários movimentos seguidos num comando só
        let previous = self.pending.borrow_mut().take();
        if let Some(id) = previous {
            id.remove();
        }
        let p = self.clone();
        let id = glib::timeout_add_local_once(Duration::from_millis(40), move || {
            p.pending.borrow_mut().take(); // já disparou: o id não vale mais
            let unmute = p.muted.replace(false);
            spawn(move || {
                run(&["pactl", "set-sink-volume", "@DEFAULT_SINK@", &format!("{vol}%")], 5);
                if unmute {
                    run(&["pactl", "set-sink-mute", "@DEFAULT_SINK@", "0"], 5);
                }
            });
        });
        *self.pending.borrow_mut() = Some(id);
    }

    fn toggle_mute(self: &Rc<Self>) {
        let p = self.clone();
        in_background(
            || run(&["pactl", "set-sink-mute", "@DEFAULT_SINK@", "toggle"], 5),
            move |_| p.load(),
        );
    }

    fn set_default(self: &Rc<Self>, name: &str) {
        let name = name.to_string();
        let p = self.clone();
        in_background(move || run(&["pactl", "set-default-sink", name.as_str()], 5), move |_| p.load());
    }
}
