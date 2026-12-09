use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub vibrance: i32,
    pub dither: bool,
    pub dither_mode: u32,
    pub scheme: u32, // 0 = system, 1 = light, 2 = dark
}

impl Default for Config {
    fn default() -> Self {
        Config {
            vibrance: 768,
            dither: false,
            dither_mode: 1,
            scheme: 0,
        }
    }
}

fn path() -> Option<PathBuf> {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
        .ok()?;
    Some(base.join("nvibrant-launcher").join("config"))
}

pub fn load() -> Config {
    let mut c = Config::default();
    if let Some(p) = path() {
        if let Ok(s) = std::fs::read_to_string(p) {
            for line in s.lines() {
                let Some((k, v)) = line.split_once('=') else {
                    continue;
                };
                match k.trim() {
                    "vibrance" => c.vibrance = v.trim().parse().unwrap_or(c.vibrance),
                    "dither" => c.dither = v.trim() == "1",
                    "dither_mode" => c.dither_mode = v.trim().parse().unwrap_or(c.dither_mode),
                    "scheme" => c.scheme = v.trim().parse().unwrap_or(c.scheme),
                    _ => {}
                }
            }
        }
    }
    c.vibrance = c.vibrance.clamp(crate::nvibrant::MIN, crate::nvibrant::MAX);
    c
}

pub fn save(c: &Config) {
    if let Some(p) = path() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let body = format!(
            "vibrance={}\ndither={}\ndither_mode={}\nscheme={}\n",
            c.vibrance,
            if c.dither { 1 } else { 0 },
            c.dither_mode,
            c.scheme
        );
        let _ = std::fs::write(p, body);
    }
}
