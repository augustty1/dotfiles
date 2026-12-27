//! Widgets base: textos, linhas clicáveis, cabeçalho com interruptor.

use crate::util::launch;
use gtk::prelude::*;
use gtk::{glib, pango};
use std::cell::OnceCell;

pub fn add_class(widget: &impl IsA<gtk::Widget>, classes: &str) {
    let ctx = widget.style_context();
    for c in classes.split_whitespace() {
        ctx.add_class(c);
    }
}

pub fn label(text: &str, classes: &str) -> gtk::Label {
    label_x(text, classes, 0.0)
}

pub fn label_x(text: &str, classes: &str, xalign: f32) -> gtk::Label {
    let lb = gtk::Label::new(Some(text));
    lb.set_xalign(xalign);
    add_class(&lb, classes);
    lb
}

pub fn vbox(spacing: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Vertical, spacing)
}

pub fn hbox(spacing: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Horizontal, spacing)
}

/// Acrescenta no fim da caixa, sem esticar.
pub fn push(container: &gtk::Box, child: &impl IsA<gtk::Widget>) {
    container.pack_start(child, false, false, 0);
}

pub fn separator() -> gtk::Separator {
    let sep = gtk::Separator::new(gtk::Orientation::Horizontal);
    add_class(&sep, "sep");
    sep
}

pub fn clear(container: &impl IsA<gtk::Container>) {
    for child in container.children() {
        container.remove(&child);
    }
}

pub fn section(text: &str) -> gtk::Label {
    label(text, "section")
}

/// Botão do tamanho de uma linha, só com texto ("Search for Devices…").
pub fn text_button(text: &str) -> gtk::Button {
    let btn = gtk::Button::new();
    add_class(&btn, "row footer");
    btn.add(&label(text, "row-title"));
    btn
}

/// Última linha do popup: abre um programa e fecha o popup.
pub fn footer(text: &str, cmd: &'static [&'static str]) -> gtk::Button {
    let btn = text_button(text);
    btn.connect_clicked(move |_| {
        launch(cmd);
        crate::close();
    });
    btn
}

/// Altura máxima da lista antes de aparecer a rolagem.
const MAX_LIST_HEIGHT: i32 = 330;

pub fn scrolled(child: &gtk::Box) -> gtk::ScrolledWindow {
    let sw = gtk::ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    sw.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    sw.set_propagate_natural_height(true);
    sw.set_max_content_height(MAX_LIST_HEIGHT);
    sw.add(child);
    // a janela já está aberta quando a lista chega: pedir a altura da lista
    // como mínimo, senão o GTK deixa a área de rolagem minúscula
    child.show_all();
    let (_, natural) = child.preferred_height();
    sw.set_min_content_height(MAX_LIST_HEIGHT.min(natural));
    sw
}

// ───────────────────────── linha clicável ─────────────────────────

pub enum Icon {
    Glyph(&'static str),
    Widget(gtk::Widget),
}

/// Linha clicável: ícone num círculo, nome e um texto/ícone à direita.
#[derive(Clone)]
pub struct Row {
    pub button: gtk::Button,
    right: gtk::Label,
}

impl Row {
    pub fn new(icon: Icon, title: &str, right: &str, active: bool, bold: bool) -> Row {
        let button = gtk::Button::new();
        add_class(&button, "row static");
        let circle = if active { "circle active" } else { "circle" };
        let icon: gtk::Widget = match icon {
            Icon::Widget(w) => {
                let holder = hbox(0);
                holder.set_valign(gtk::Align::Center);
                add_class(&holder, circle);
                holder.pack_start(&w, true, true, 0);
                holder.upcast()
            }
            Icon::Glyph(g) => label_x(g, &format!("glyph {circle}"), 0.5).upcast(),
        };
        let title = label(title, if bold { "row-title bold" } else { "row-title" });
        title.set_ellipsize(pango::EllipsizeMode::End);
        title.set_hexpand(true);
        let right = label_x(right, "row-right", 1.0);

        let content = hbox(10);
        content.pack_start(&icon, false, false, 0);
        content.pack_start(&title, true, true, 0);
        content.pack_end(&right, false, false, 0);
        button.add(&content);
        Row { button, right }
    }

    /// Torna a linha clicável (sem isto ela não reage ao mouse).
    pub fn on_click(self, f: impl Fn(&Row) + 'static) -> Row {
        self.button.style_context().remove_class("static");
        let row = self.clone();
        self.button.connect_clicked(move |_| f(&row));
        self
    }

    pub fn set_right(&self, text: &str) {
        self.right.set_text(text);
    }
}

// ─────────────────────────── cabeçalho ───────────────────────────

/// Título em negrito e, à direita, um interruptor ou um texto.
pub struct Header {
    pub root: gtk::Box,
    switch: Option<gtk::Switch>,
    handler: OnceCell<glib::SignalHandlerId>,
}

impl Header {
    fn base(title: &str) -> gtk::Box {
        let root = hbox(8);
        add_class(&root, "header");
        root.pack_start(&label(title, "title"), true, true, 0);
        root
    }

    pub fn plain(title: &str) -> Header {
        Header { root: Self::base(title), switch: None, handler: OnceCell::new() }
    }

    pub fn with_text(title: &str, right: &str) -> Header {
        let root = Self::base(title);
        root.pack_end(&label_x(right, "title-right", 1.0), false, false, 0);
        Header { root, switch: None, handler: OnceCell::new() }
    }

    /// Com interruptor; a ação é ligada depois, com `on_toggle`.
    pub fn with_switch(title: &str) -> Header {
        let root = Self::base(title);
        let switch = gtk::Switch::new();
        switch.set_valign(gtk::Align::Center);
        root.pack_end(&switch, false, false, 0);
        Header { root, switch: Some(switch), handler: OnceCell::new() }
    }

    pub fn on_toggle(&self, f: impl Fn(bool) + 'static) {
        if let Some(switch) = &self.switch {
            let id = switch.connect_active_notify(move |s| f(s.is_active()));
            let _ = self.handler.set(id);
        }
    }

    /// Muda o interruptor sem disparar a ação.
    pub fn set_active(&self, value: bool) {
        let Some(switch) = &self.switch else { return };
        match self.handler.get() {
            Some(id) => {
                switch.block_signal(id);
                switch.set_active(value);
                switch.unblock_signal(id);
            }
            None => switch.set_active(value),
        }
    }
}
