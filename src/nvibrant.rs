use std::path::PathBuf;
use std::process::Command;

pub const MIN: i32 = -1024;
pub const MAX: i32 = 1023;
pub const PORTS: usize = 6;

fn bin_path() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("PATH") {
        for dir in path.split(':') {
            if dir.is_empty() {
                continue;
            }
            let p = PathBuf::from(dir).join("nvibrant");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let p = PathBuf::from(home).join(".local/bin/nvibrant");
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn spawn(attr: Option<&str>, value: i32) {
    let Some(bin) = bin_path() else {
        eprintln!("nvibrant not found in PATH or ~/.local/bin");
        return;
    };
    let mut cmd = Command::new(bin);
    if let Some(a) = attr {
        cmd.env("ATTRIBUTE", a);
    }
    let v = value.to_string();
    for _ in 0..PORTS {
        cmd.arg(&v);
    }
    let _ = cmd.spawn();
}

pub fn apply_vibrance(value: i32) {
    spawn(None, value);
}

pub fn apply_dithering(on: bool, mode: u32) {
    if on {
        spawn(Some("dithering"), 1);
        spawn(Some("dithering-mode"), mode as i32);
    } else {
        spawn(Some("dithering"), 2);
    }
}
