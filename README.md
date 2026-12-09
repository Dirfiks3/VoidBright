<div align="center">

<img src="docs/banner.svg" alt="VoidBright" width="100%">

# VoidBright

**A native GNOME control panel for NVIDIA Digital Vibrance on Wayland.**

Turn the missing “saturation” slider back on — cleanly, natively, without X11.

<br>

[![License: MIT](https://img.shields.io/badge/License-MIT-4f8cff?style=for-the-badge)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![GTK4](https://img.shields.io/badge/GTK-4-4A90D9?style=for-the-badge&logo=gtk&logoColor=white)](https://gtk.org/)
[![libadwaita](https://img.shields.io/badge/libadwaita-1.4%2B-8b7cff?style=for-the-badge)](https://gnome.pages.gitlab.gnome.org/libadwaita/)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%C2%B7%20Wayland-f5c518?style=for-the-badge&logo=linux&logoColor=black)](#)

</div>

---

## ✨ Why VoidBright?

On **Wayland**, NVIDIA users lose the *Digital Vibrance* control that
`nvidia-settings` exposes on X11 — GNOME and the NVIDIA panel simply don't show a
saturation slider there. [`nvibrant`](https://github.com/Tremeschin/nvibrant)
solved the hard part by talking to the driver through `/dev/nvidia-modeset`.

**VoidBright is the pretty part:** a native GTK4 / libadwaita front-end that feels
like a real system settings panel instead of a terminal incantation.

---

## 🎛 Features

| | |
|---|---|
| 🎚️ **Saturation** | Full range slider (`-1024 … 1023`) with live percentage and one-click presets — *Off · Soft · Standard · Vivid · Max*. |
| 🌫️ **Dithering** | Toggle plus mode selection — `None`, `Dynamic 2×2`, `Static 2×2`, `Temporal`. |
| 🌙 **Warm tone** | Comfortable warm filter through GNOME **Night Light** with temperature presets. |
| 🎨 **Appearance** | System / Light / Dark colour scheme and the native GNOME **accent colour**. |
| 💾 **Persistent** | Everything is remembered across restarts. |
| 🪶 **Tiny & native** | ~400 KB binary, real `AdwPreferencesPage` widgets, zero web-tech. |

<br>

<div align="center">
<sub>Built with GTK4 · libadwaita · Rust — no CSS hacks, no Electron, no X11.</sub>
</div>

---

## 🚀 Install

### Option 1 — Build from source (any distro)

```bash
# dependencies
sudo dnf install gtk4-devel libadwaita-devel    # Fedora
# sudo apt install libgtk-4-dev libadwaita-1-dev  # Debian/Ubuntu

# backend
pipx install nvibrant

# build & install for the current user
git clone https://github.com/Dirfiks3/VoidBright.git
cd VoidBright
cargo build --release
install -Dm755 target/release/nvibrant-launcher ~/.local/bin/nvibrant-launcher
install -Dm644 packaging/nvibrant-launcher.desktop ~/.local/share/applications/
install -Dm644 packaging/nvibrant-launcher.svg ~/.local/share/icons/hicolor/scalable/apps/
update-desktop-database ~/.local/share/applications
```

Then launch **“Сочность экрана” / VoidBright** from your app menu, or run
`nvibrant-launcher`.

<details>
<summary><b>Option 2 — Fedora RPM</b></summary>

```bash
rpmbuild --define "_topdir $PWD/rpmbuild" -bb packaging/nvibrant-launcher.spec
sudo dnf install rpmbuild/RPMS/x86_64/nvibrant-launcher-*.rpm
```

</details>

> **Requires** a working [`nvibrant`](https://github.com/Tremeschin/nvibrant) —
> VoidBright uses it as the driver back-end.

---

## 🧠 How it works

```
┌─────────────┐   spawn    ┌───────────┐   ioctl    ┌─────────────────────┐
│  VoidBright │ ─────────▶ │  nvibrant │ ─────────▶ │ /dev/nvidia-modeset │
│  (GTK4 UI)  │            │  (CLI)    │            │  NVIDIA driver      │
└─────────────┘            └───────────┘            └─────────────────────┘
```

VoidBright never touches the driver itself — it spawns `nvibrant` with the right
arguments, which performs the low-level `ioctl` calls. The UI just makes it
pleasant. Appearance settings go through `gsettings` (GNOME colour scheme &
accent, Night Light).

---

## ⚙️ Configuration

Settings live in `~/.config/nvibrant-launcher/config`:

| Key | Meaning |
|-----|---------|
| `vibrance` | Last saturation value (`-1024 … 1023`) |
| `dither` | Dithering enabled (`0` / `1`) |
| `dither_mode` | `0` None · `1` Dynamic 2×2 · `2` Static 2×2 · `3` Temporal |
| `scheme` | `0` System · `1` Light · `2` Dark |

Night Light state and the accent colour are read from / written to GNOME’s own
`gsettings` schemas.

---

## ⚠️ Limitations

- Only **saturation** and **dithering** are genuine NVIDIA/`nvibrant` controls.
- The warm tone is GNOME Night Light (a full-screen warm filter). A **blue /
  cold** tint is **not** available on Wayland with the NVIDIA driver.
- The accent selector changes the **system-wide** GNOME accent colour.

---

## 📄 License

[MIT](LICENSE) © 2026 Dirfiks3

<div align="center"><sub>Made for people who paid for their pixels and want them to glow.</sub></div>
