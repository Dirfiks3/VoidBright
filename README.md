# VoidBright

A native **GTK4 + libadwaita** control panel for NVIDIA **Digital Vibrance**
(colour saturation) on **Wayland**, plus dithering and a couple of GNOME
quality-of-life switches.

It is a small front-end for [`nvibrant`](https://github.com/Tremeschin/nvibrant),
which talks to the NVIDIA driver directly through `/dev/nvidia-modeset`. That is
why it works on Wayland at all — `nvidia-settings` only exposes Digital Vibrance
on X11.

## Why

GNOME on Wayland has no "vibrance / saturation" slider, and the NVIDIA control
panel doesn't provide one there either. `nvibrant` fixes that; VoidBright gives
it a clean native GUI.

## Features

- **Saturation** slider (`-1024 … 1023`) with live value/percent and presets
  (Off / Soft / Standard / Vivid / Max).
- **Dithering** on/off and mode (`None`, `Dynamic 2x2`, `Static 2x2`, `Temporal`).
- **Warm screen tone** via GNOME Night Light (temperature presets).
- **Appearance**: system / light / dark colour scheme and a native GNOME accent
  colour.
- Settings persist in `~/.config/nvibrant-launcher/config`.

## Requirements

- Rust (edition 2021)
- GTK4 and libadwaita development headers
  - Fedora: `sudo dnf install gtk4-devel libadwaita-devel`
  - Debian/Ubuntu: `sudo apt install libgtk-4-dev libadwaita-1-dev`
- [`nvibrant`](https://github.com/Tremeschin/nvibrant), e.g. `pipx install nvibrant`

## Build & run

```sh
cargo build --release
./target/release/nvibrant-launcher
```

Install for the current user:

```sh
install -Dm755 target/release/nvibrant-launcher ~/.local/bin/nvibrant-launcher
install -Dm644 packaging/nvibrant-launcher.desktop ~/.local/share/applications/
install -Dm644 packaging/nvibrant-launcher.svg ~/.local/share/icons/hicolor/scalable/apps/
update-desktop-database ~/.local/share/applications
```

## RPM (Fedora)

```sh
rpmbuild --define "_topdir $PWD/rpmbuild" -bb packaging/nvibrant-launcher.spec
sudo dnf install rpmbuild/RPMS/x86_64/nvibrant-launcher-*.rpm
```

## Notes & limitations

- Only **saturation** and **dithering** are real NVIDIA/`nvibrant` controls.
- The "warm tone" is GNOME Night Light (a full-screen warm filter). A **blue /
  cold** tint is not available on Wayland with the NVIDIA driver.
- The accent selector changes the **system** GNOME accent
  (`org.gnome.desktop.interface accent-color`).

## License

MIT
