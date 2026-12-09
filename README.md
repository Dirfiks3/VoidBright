<div align="center">

<img src="docs/banner.svg" alt="VoidBright" width="100%">

# VoidBright

[![License: MIT](https://img.shields.io/badge/License-MIT-4f8cff?style=for-the-badge)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![GTK4](https://img.shields.io/badge/GTK-4-4A90D9?style=for-the-badge&logo=gtk&logoColor=white)](https://gtk.org/)
[![libadwaita](https://img.shields.io/badge/libadwaita-1.4%2B-8b7cff?style=for-the-badge)](https://gnome.pages.gitlab.gnome.org/libadwaita/)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%C2%B7%20Wayland-f5c518?style=for-the-badge&logo=linux&logoColor=black)](#)

</div>

GTK4 + libadwaita front-end for [nvibrant](https://github.com/Tremeschin/nvibrant).

It lets you set NVIDIA Digital Vibrance (colour saturation) on Wayland, where
nvidia-settings doesn't expose it. nvibrant does the actual work by calling into
the NVIDIA driver through `/dev/nvidia-modeset`; VoidBright just drives it, gives
you a GUI, and remembers your settings.

**Wayland only.** This is built for a Wayland session (GNOME on Wayland with the
NVIDIA driver). It does not use X11 and does not fall back to nvidia-settings.

## Features

- Saturation slider from -1024 to 1023, with the current value and percentage,
  plus presets: off, soft, standard, vivid, max.
- Dithering on/off and mode selection (none, dynamic 2x2, static 2x2, temporal).
- Warm screen tone through GNOME Night Light, with a few temperature presets.
- Colour scheme (system / light / dark) and the GNOME accent colour.
- Settings are saved in `~/.config/nvibrant-launcher/config`.

## Requirements

- Rust (edition 2021).
- GTK4 and libadwaita development headers:
  - Fedora: `sudo dnf install gtk4-devel libadwaita-devel`
  - Debian/Ubuntu: `sudo apt install libgtk-4-dev libadwaita-1-dev`
- [nvibrant](https://github.com/Tremeschin/nvibrant), for example
  `pipx install nvibrant`.

## Install from a release

Grab the asset for your system from the
[releases page](https://github.com/Dirfiks3/VoidBright/releases).

Fedora (RPM):

```
sudo dnf install ./nvibrant-launcher-0.3.0-1.fc45.x86_64.rpm
```

Debian / Ubuntu (DEB):

```
sudo apt install ./nvibrant-launcher_0.3.0_amd64.deb
```

AppImage (any distro, no install):

```
chmod +x VoidBright-0.3.0-x86_64.AppImage
./VoidBright-0.3.0-x86_64.AppImage
```

All three need [`nvibrant`](https://github.com/Tremeschin/nvibrant) in `PATH`, for
example `pipx install nvibrant`.

## Build and run

```
cargo build --release
./target/release/nvibrant-launcher
```

## Install for the current user

```
install -Dm755 target/release/nvibrant-launcher ~/.local/bin/nvibrant-launcher
install -Dm644 packaging/nvibrant-launcher.desktop ~/.local/share/applications/
install -Dm644 packaging/nvibrant-launcher.svg ~/.local/share/icons/hicolor/scalable/apps/
update-desktop-database ~/.local/share/applications
```

Then start it from the app menu or run `nvibrant-launcher`.

## Fedora RPM

```
rpmbuild --define "_topdir $PWD/rpmbuild" -bb packaging/nvibrant-launcher.spec
sudo dnf install rpmbuild/RPMS/x86_64/nvibrant-launcher-*.rpm
```

## Configuration

Settings are stored in `~/.config/nvibrant-launcher/config`:

| Key | Meaning |
|-----|---------|
| `vibrance` | Last saturation value (-1024 to 1023) |
| `dither` | Dithering enabled (0 or 1) |
| `dither_mode` | 0 none, 1 dynamic 2x2, 2 static 2x2, 3 temporal |
| `scheme` | 0 system, 1 light, 2 dark |

Night Light and the accent colour are read from and written to GNOME's gsettings
schemas, not this file.

## Limitations

- Saturation and dithering are the only real NVIDIA/nvibrant controls here.
- The warm tone is GNOME Night Light, a full-screen warm filter. A blue or cold
  tint is not available on Wayland with the NVIDIA driver.
- The accent selector changes the system-wide GNOME accent colour.

## License

MIT. See [LICENSE](LICENSE).
