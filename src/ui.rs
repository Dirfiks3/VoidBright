use adw::prelude::*;
use adw::ColorScheme;
use gtk::{glib, Orientation};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use crate::config;
use crate::gnome;
use crate::nvibrant::{self, MAX, MIN};

const TEMPS: [(&str, u32); 4] = [
    ("Белый 6500K", 6500),
    ("Нейтральный 5300K", 5300),
    ("Тёплый 4400K", 4400),
    ("Жёлтый 3400K", 3400),
];

fn percent(v: i32) -> f64 {
    100.0 + (v as f64 / 1023.0) * 100.0
}

fn group(title: &str) -> adw::PreferencesGroup {
    let g = adw::PreferencesGroup::new();
    g.set_title(title);
    g
}

pub fn build(app: &adw::Application) {
    let selftest = std::env::var_os("NVIBRANT_SELFTEST").is_some();
    let cfg = Rc::new(RefCell::new(config::load()));

    let style = adw::StyleManager::default();
    style.set_color_scheme(match cfg.borrow().scheme {
        1 => ColorScheme::ForceLight,
        2 => ColorScheme::ForceDark,
        _ => ColorScheme::Default,
    });

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Сочность экрана")
        .default_width(480)
        .default_height(720)
        .build();

    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&adw::WindowTitle::new(
        "Сочность экрана",
        "NVIDIA · Wayland",
    )));

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);

    let page = adw::PreferencesPage::new();

    // ---- Насыщенность ---------------------------------------------------
    let sat_group = group("Насыщенность");
    let sat_row = adw::ActionRow::new();
    sat_row.set_title("Уровень");
    sat_row.set_activatable(false);
    let initial_v = cfg.borrow().vibrance;
    sat_row.set_subtitle(&format!("{} · {:.0}%", initial_v, percent(initial_v)));

    let scale = gtk::Scale::with_range(Orientation::Horizontal, MIN as f64, MAX as f64, 1.0);
    scale.set_value(initial_v as f64);
    scale.set_draw_value(false);
    scale.set_size_request(250, -1);
    scale.set_valign(gtk::Align::Center);
    sat_row.add_suffix(&scale);
    sat_group.add(&sat_row);

    let presets = gtk::Box::new(Orientation::Horizontal, 0);
    presets.add_css_class("linked");
    presets.set_halign(gtk::Align::Center);
    presets.set_margin_top(8);
    presets.set_margin_bottom(8);
    for (name, val) in [
        ("Выкл", 0),
        ("Мягко", 256),
        ("Стандарт", 512),
        ("Сочнее", 768),
        ("Максимум", 1023),
    ] {
        let b = gtk::Button::with_label(name);
        let sc = scale.clone();
        b.connect_clicked(move |_| {
            sc.set_value(val as f64);
        });
        presets.append(&b);
    }
    sat_group.add(&presets);
    page.add(&sat_group);

    // ---- Dithering ------------------------------------------------------
    let dith_group = group("Dithering");
    let dith_switch = adw::SwitchRow::new();
    dith_switch.set_title("Включить dithering");
    dith_switch.set_active(cfg.borrow().dither);
    dith_group.add(&dith_switch);

    let mode_model = gtk::StringList::new(&["None", "Dynamic 2x2", "Static 2x2", "Temporal"]);
    let mode_row = adw::ComboRow::new();
    mode_row.set_title("Режим");
    mode_row.set_model(Some(&mode_model));
    mode_row.set_selected(cfg.borrow().dither_mode);
    mode_row.set_sensitive(cfg.borrow().dither);
    dith_group.add(&mode_row);
    page.add(&dith_group);

    // ---- Тон экрана -----------------------------------------------------
    let tone_group = group("Тон экрана");
    let nl_switch = adw::SwitchRow::new();
    nl_switch.set_title("Тёплый фильтр (Night Light)");
    nl_switch.set_subtitle("Фильтр GNOME на весь экран");
    nl_switch.set_active(gnome::night_light_enabled());
    tone_group.add(&nl_switch);

    let temp_names: Vec<&str> = TEMPS.iter().map(|t| t.0).collect();
    let temp_model = gtk::StringList::new(&temp_names);
    let current_temp = gnome::night_light_temperature();
    let temp_index = TEMPS
        .iter()
        .position(|t| t.1 == current_temp)
        .unwrap_or(0) as u32;
    let temp_row = adw::ComboRow::new();
    temp_row.set_title("Температура");
    temp_row.set_model(Some(&temp_model));
    temp_row.set_selected(temp_index);
    temp_row.set_sensitive(nl_switch.is_active());
    tone_group.add(&temp_row);

    let blue_note = adw::ActionRow::new();
    blue_note.set_title("Холодный/синий тон недоступен");
    blue_note.set_subtitle("NVIDIA на Wayland умеет только тёплый сдвиг через GNOME.");
    blue_note.set_activatable(false);
    tone_group.add(&blue_note);
    page.add(&tone_group);

    // ---- Оформление -----------------------------------------------------
    let look_group = group("Оформление");
    let scheme_model = gtk::StringList::new(&["Системная", "Светлая", "Тёмная"]);
    let scheme_row = adw::ComboRow::new();
    scheme_row.set_title("Тема");
    scheme_row.set_model(Some(&scheme_model));
    scheme_row.set_selected(cfg.borrow().scheme);
    look_group.add(&scheme_row);

    let accent_names: Vec<&str> = gnome::ACCENTS.iter().map(|a| a.1).collect();
    let accent_model = gtk::StringList::new(&accent_names);
    let current_accent = gnome::accent();
    let accent_index = gnome::ACCENTS
        .iter()
        .position(|a| a.0 == current_accent)
        .unwrap_or(0) as u32;
    let accent_row = adw::ComboRow::new();
    accent_row.set_title("Акцент");
    accent_row.set_subtitle("Цвет системы (GNOME)");
    accent_row.set_model(Some(&accent_model));
    accent_row.set_selected(accent_index);
    look_group.add(&accent_row);
    page.add(&look_group);

    toolbar.set_content(Some(&page));
    window.set_content(Some(&toolbar));
    if selftest {
        let app = app.clone();
        glib::timeout_add_local(Duration::from_millis(300), move || {
            println!("selftest: UI построен без ошибок");
            app.quit();
            glib::ControlFlow::Break
        });
    } else {
        window.present();
    }

    // ---- wiring: насыщенность ------------------------------------------
    {
        let row = sat_row.clone();
        let cfg = cfg.clone();
        let pending = Rc::new(Cell::new(initial_v));
        let scheduled = Rc::new(Cell::new(false));
        scale.connect_value_changed(move |s| {
            let v = (s.value().round() as i32).clamp(MIN, MAX);
            row.set_subtitle(&format!("{} · {:.0}%", v, percent(v)));
            pending.set(v);
            if scheduled.get() {
                return;
            }
            scheduled.set(true);
            let pending = pending.clone();
            let scheduled = scheduled.clone();
            let cfg = cfg.clone();
            glib::timeout_add_local(Duration::from_millis(80), move || {
                let v = pending.get();
                nvibrant::apply_vibrance(v);
                cfg.borrow_mut().vibrance = v;
                config::save(&cfg.borrow());
                scheduled.set(false);
                glib::ControlFlow::Break
            });
        });
    }

    // ---- wiring: dithering ---------------------------------------------
    {
        let cfg = cfg.clone();
        let combo = mode_row.clone();
        dith_switch.connect_active_notify(move |row| {
            let on = row.is_active();
            combo.set_sensitive(on);
            if cfg.borrow().dither == on {
                return;
            }
            cfg.borrow_mut().dither = on;
            let mode = cfg.borrow().dither_mode;
            config::save(&cfg.borrow());
            nvibrant::apply_dithering(on, mode);
        });
    }
    {
        let cfg = cfg.clone();
        mode_row.connect_selected_notify(move |row| {
            let mode = row.selected();
            if mode > 3 {
                return;
            }
            cfg.borrow_mut().dither_mode = mode;
            config::save(&cfg.borrow());
            if cfg.borrow().dither {
                nvibrant::apply_dithering(true, mode);
            }
        });
    }

    // ---- wiring: night light -------------------------------------------
    {
        let combo = temp_row.clone();
        nl_switch.connect_active_notify(move |row| {
            let on = row.is_active();
            combo.set_sensitive(on);
            gnome::set_night_light_enabled(on);
        });
    }
    {
        let switch = nl_switch.clone();
        temp_row.connect_selected_notify(move |row| {
            let idx = row.selected() as usize;
            if let Some((_, t)) = TEMPS.get(idx) {
                gnome::set_night_light_temperature(*t);
                gnome::set_night_light_enabled(true);
                switch.set_active(true);
            }
        });
    }

    // ---- wiring: appearance --------------------------------------------
    {
        let cfg = cfg.clone();
        let style = style.clone();
        scheme_row.connect_selected_notify(move |row| {
            let s = row.selected();
            cfg.borrow_mut().scheme = s;
            config::save(&cfg.borrow());
            style.set_color_scheme(match s {
                1 => ColorScheme::ForceLight,
                2 => ColorScheme::ForceDark,
                _ => ColorScheme::Default,
            });
        });
    }
    accent_row.connect_selected_notify(move |row| {
        let idx = row.selected() as usize;
        if let Some((value, _)) = gnome::ACCENTS.get(idx) {
            gnome::set_accent(value);
        }
    });

    // apply saved vibrance/dithering on startup
    if selftest {
        println!("selftest: дерево виджетов собрано, окно не показывалось");
    } else {
        let c = cfg.borrow().clone();
        nvibrant::apply_vibrance(c.vibrance);
        nvibrant::apply_dithering(c.dither, c.dither_mode);
    }
}
