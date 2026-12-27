//! Popups da barra no estilo macOS, com as cores Everforest (claro).
//!
//! Uso: waybar-popup wifi|bluetooth|sound|battery|calendar
//!
//! Abre uma janelinha no canto superior direito. Fecha com Esc, clicando fora
//! ou chamando o mesmo popup de novo (clique no mesmo ícone da barra).
//! A aparência vem de ~/.config/waybar/popups/style.css.

mod battery;
mod bluetooth;
mod calendar;
mod sound;
mod ui;
mod util;
mod wifi;

use gtk::prelude::*;
use gtk::{gdk, glib};
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

const KINDS: [&str; 5] = ["wifi", "bluetooth", "sound", "battery", "calendar"];

// ───────────────────── uma instância por vez ─────────────────────

fn pidfile() -> PathBuf {
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(runtime).join("waybar-popup.pid")
}

fn read_pidfile() -> Option<(i32, String)> {
    let content = util::read_sys(pidfile())?;
    let mut parts = content.split_whitespace();
    let pid = parts.next()?.parse().ok()?;
    let kind = parts.next()?.to_string();
    Some((pid, kind))
}

fn is_our_popup(pid: i32) -> bool {
    util::read_sys(format!("/proc/{pid}/comm")).as_deref() == Some("waybar-popup")
}

/// Fecha o popup aberto. Devolve false se era o mesmo (clique de novo = fechar).
fn take_over(kind: &str) -> bool {
    let me = std::process::id() as i32;
    if let Some((pid, old_kind)) = read_pidfile() {
        if pid != me && is_our_popup(pid) {
            unsafe { libc::kill(pid, libc::SIGTERM) };
            if old_kind == kind {
                let _ = fs::remove_file(pidfile());
                return false;
            }
        }
    }
    let _ = fs::write(pidfile(), format!("{me} {kind}"));
    true
}

fn release() {
    if read_pidfile().is_some_and(|(pid, _)| pid == std::process::id() as i32) {
        let _ = fs::remove_file(pidfile());
    }
}

thread_local! {
    static CLOSED: Cell<bool> = const { Cell::new(false) };
}

/// Fecha o popup (uma vez só, venha de onde vier o pedido).
pub fn close() {
    if CLOSED.with(|c| c.replace(true)) {
        return;
    }
    release();
    gtk::main_quit();
}

// ─────────────────────────── a janela ───────────────────────────

fn transparent(window: &gtk::Window) {
    if let Some(visual) = GtkWindowExt::screen(window).and_then(|s| s.rgba_visual()) {
        window.set_visual(Some(&visual));
    }
    window.set_app_paintable(true);
}

fn build_popup(kind: &str) {
    // janela invisível atrás do popup: clicar fora fecha
    let catcher = gtk::Window::new(gtk::WindowType::Toplevel);
    catcher.init_layer_shell();
    catcher.set_namespace("waybar-popup-catcher");
    catcher.set_layer(Layer::Top);
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        catcher.set_anchor(edge, true);
    }
    catcher.set_exclusive_zone(0); // fica abaixo da barra
    catcher.set_keyboard_mode(KeyboardMode::None);
    transparent(&catcher);
    ui::add_class(&catcher, "catcher");
    catcher.add_events(gdk::EventMask::BUTTON_PRESS_MASK);
    catcher.connect_button_press_event(|_, _| {
        close();
        glib::Propagation::Stop
    });

    let win = gtk::Window::new(gtk::WindowType::Toplevel);
    win.init_layer_shell();
    win.set_namespace("waybar-popup");
    win.set_layer(Layer::Overlay);
    win.set_anchor(Edge::Top, true);
    win.set_anchor(Edge::Right, true);
    win.set_layer_shell_margin(Edge::Top, 0);
    win.set_layer_shell_margin(Edge::Right, 0);
    // como um menu do Mac: o teclado fica no popup enquanto ele está aberto
    win.set_keyboard_mode(KeyboardMode::Exclusive);
    transparent(&win);
    ui::add_class(&win, "popup-window");
    win.connect_key_press_event(|_, event| {
        if event.keyval() == gdk::keys::constants::Escape {
            close();
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    // só o campo de senha recebe o teclado: espaço/Enter nunca acionam
    // interruptores ou botões sem querer
    win.connect_set_focus(|win, widget| {
        if widget.is_some_and(|w| !w.is::<gtk::Entry>()) {
            let win = win.clone();
            glib::idle_add_local_once(move || win.set_focus(None::<&gtk::Widget>));
        }
    });

    let card = ui::vbox(0);
    ui::add_class(&card, "card");
    card.set_size_request(310, -1);
    let panel = match kind {
        "wifi" => wifi::build(),
        "bluetooth" => bluetooth::build(),
        "sound" => sound::build(),
        "battery" => battery::build(),
        _ => calendar::build(),
    };
    card.pack_start(&panel, true, true, 0);
    win.add(&card);

    catcher.show_all();
    win.show_all();
    catcher.connect_destroy(|_| close());
    win.connect_destroy(|_| close());
}

fn main() {
    let kind = std::env::args().nth(1).unwrap_or_default();
    if !KINDS.contains(&kind.as_str()) {
        eprintln!("usage: waybar-popup {}", KINDS.join("|"));
        std::process::exit(1);
    }
    if !take_over(&kind) {
        return;
    }
    if gtk::init().is_err() {
        eprintln!("waybar-popup: não consegui iniciar o GTK");
        release();
        std::process::exit(1);
    }

    let css = gtk::CssProvider::new();
    let css_path = util::config_dir().join("waybar/popups/style.css");
    if let Err(e) = css.load_from_path(&css_path.to_string_lossy()) {
        eprintln!("waybar-popup: {}: {e}", css_path.display());
    }
    if let Some(screen) = gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(&screen, &css, gtk::STYLE_PROVIDER_PRIORITY_USER);
    }

    build_popup(&kind);
    for sig in [libc::SIGTERM, libc::SIGINT] {
        glib::unix_signal_add_local(sig, || {
            close();
            glib::ControlFlow::Break
        });
    }
    gtk::main();
    release();
}
