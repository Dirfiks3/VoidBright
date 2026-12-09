use std::process::Command;

const COLOR_SCHEMA: &str = "org.gnome.settings-daemon.plugins.color";
const IFACE_SCHEMA: &str = "org.gnome.desktop.interface";

/// Native GNOME accent colors (libadwaita / gnome-shell).
pub const ACCENTS: [(&str, &str); 9] = [
    ("blue", "Синий"),
    ("teal", "Бирюзовый"),
    ("green", "Зелёный"),
    ("yellow", "Жёлтый"),
    ("orange", "Оранжевый"),
    ("red", "Красный"),
    ("pink", "Розовый"),
    ("purple", "Фиолетовый"),
    ("slate", "Серый"),
];

fn get(schema: &str, key: &str) -> Option<String> {
    let out = Command::new("gsettings")
        .args(["get", schema, key])
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn set(schema: &str, key: &str, value: &str) {
    let _ = Command::new("gsettings")
        .args(["set", schema, key, value])
        .status();
}

fn unquote(s: &str) -> String {
    s.trim().trim_matches('\'').to_string()
}

// ---- Night Light -------------------------------------------------------

pub fn night_light_enabled() -> bool {
    get(COLOR_SCHEMA, "night-light-enabled")
        .map(|s| s == "true")
        .unwrap_or(false)
}

pub fn night_light_temperature() -> u32 {
    get(COLOR_SCHEMA, "night-light-temperature")
        .and_then(|s| s.split_whitespace().last().and_then(|t| t.parse().ok()))
        .unwrap_or(6500)
}

pub fn set_night_light_enabled(on: bool) {
    set(
        COLOR_SCHEMA,
        "night-light-enabled",
        if on { "true" } else { "false" },
    );
}

pub fn set_night_light_temperature(t: u32) {
    set(COLOR_SCHEMA, "night-light-temperature", &t.to_string());
}

// ---- Accent ------------------------------------------------------------

pub fn accent() -> String {
    get(IFACE_SCHEMA, "accent-color")
        .map(|s| unquote(&s))
        .unwrap_or_else(|| "blue".to_string())
}

pub fn set_accent(value: &str) {
    set(IFACE_SCHEMA, "accent-color", value);
}
