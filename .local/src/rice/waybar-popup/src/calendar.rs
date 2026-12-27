//! Popup do calendário (semana começando no domingo, como no Mac).

use crate::ui;
use gtk::glib;
use gtk::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
    "November", "December",
];
const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

// datas como "dias desde 1970-01-01" (algoritmo de Howard Hinnant)
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// Dia da semana com domingo = 0 (1970-01-01 foi uma quinta).
fn weekday_sun0(days: i64) -> i64 {
    (days + 4).rem_euclid(7)
}

struct CalendarPanel {
    today: i64,
    year: Cell<i64>,
    month: Cell<i64>,
    month_label: gtk::Label,
    grid: gtk::Grid,
}

pub fn build() -> gtk::Widget {
    let now = glib::DateTime::now_local().expect("data local");
    let (year, month, day) = (now.year() as i64, now.month() as i64, now.day_of_month() as i64);

    let root = ui::vbox(2);
    let weekday = WEEKDAYS[(now.day_of_week() - 1) as usize];
    let big = format!("{weekday}, {} {day}", MONTHS[(month - 1) as usize]);
    ui::push(&root, &ui::label(&big, "title"));
    ui::push(&root, &ui::separator());

    let nav = ui::hbox(4);
    let month_label = ui::label("", "month");
    let prev = gtk::Button::new();
    ui::add_class(&prev, "glyph-btn small");
    prev.add(&ui::label_x("\u{f0141}", "glyph", 0.5));
    let next = gtk::Button::new();
    ui::add_class(&next, "glyph-btn small");
    next.add(&ui::label_x("\u{f0142}", "glyph", 0.5));
    nav.pack_start(&month_label, true, true, 0);
    nav.pack_end(&next, false, false, 0);
    nav.pack_end(&prev, false, false, 0);
    ui::push(&root, &nav);

    let grid = gtk::Grid::new();
    grid.set_column_homogeneous(true);
    grid.set_row_spacing(2);
    grid.set_column_spacing(2);
    ui::add_class(&grid, "calendar");
    ui::push(&root, &grid);

    let panel = Rc::new(CalendarPanel {
        today: days_from_civil(year, month, day),
        year: Cell::new(year),
        month: Cell::new(month),
        month_label,
        grid,
    });
    let p = panel.clone();
    prev.connect_clicked(move |_| p.shift(-1));
    let p = panel.clone();
    next.connect_clicked(move |_| p.shift(1));
    panel.draw();
    root.upcast()
}

impl CalendarPanel {
    fn shift(&self, delta: i64) {
        let m = self.month.get() - 1 + delta;
        self.year.set(self.year.get() + m.div_euclid(12));
        self.month.set(m.rem_euclid(12) + 1);
        self.draw();
    }

    fn draw(&self) {
        let (year, month) = (self.year.get(), self.month.get());
        ui::clear(&self.grid);
        self.month_label.set_text(&format!("{} {year}", MONTHS[(month - 1) as usize]));
        for (col, d) in "SMTWTFS".chars().enumerate() {
            self.grid.attach(&ui::label_x(&d.to_string(), "weekday", 0.5), col as i32, 0, 1, 1);
        }

        // semanas inteiras, do domingo antes do dia 1 ao sábado depois do último dia
        let first = days_from_civil(year, month, 1);
        let (ny, nm) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
        let last = days_from_civil(ny, nm, 1) - 1;
        let start = first - weekday_sun0(first);
        let end = last + (6 - weekday_sun0(last));
        for (i, day) in (start..=end).enumerate() {
            let (_, m, d) = civil_from_days(day);
            let mut classes = String::from("day");
            if m != month {
                classes += " other";
            }
            if day == self.today {
                classes += " today";
            }
            let (row, col) = (i as i32 / 7 + 1, i as i32 % 7);
            self.grid.attach(&ui::label_x(&d.to_string(), &classes, 0.5), col, row, 1, 1);
        }
        self.grid.show_all();
    }
}
