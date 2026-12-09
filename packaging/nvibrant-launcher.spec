Name:           nvibrant-launcher
Version:        0.3.0
Release:        1%{?dist}
Summary:        Native GTK4/libadwaita control for NVIDIA digital vibrance on Wayland
License:        MIT
BuildArch:      x86_64
Requires:       gtk4
Requires:       libadwaita

%description
A native GNOME (GTK4 + libadwaita) control panel for NVIDIA Digital Vibrance
on Wayland. It is a front-end for the `nvibrant` tool, which talks to the
driver through /dev/nvidia-modeset and therefore works without an X11 session.

Features: vibrance slider with presets, dithering control, warm screen tone via
GNOME Night Light, and system accent / colour-scheme selection.

%prep

%build

%install
install -Dpm 0755 /home/slasherliev/nvibrant-launcher/target/release/nvibrant-launcher %{buildroot}%{_bindir}/nvibrant-launcher
install -Dpm 0644 /home/slasherliev/nvibrant-launcher/packaging/nvibrant-launcher.desktop %{buildroot}%{_datadir}/applications/nvibrant-launcher.desktop
install -Dpm 0644 /home/slasherliev/nvibrant-launcher/packaging/nvibrant-launcher.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/nvibrant-launcher.svg

%post
gtk-update-icon-cache -q %{_datadir}/icons/hicolor &>/dev/null || :
update-desktop-database %{_datadir}/applications &>/dev/null || :

%postun
gtk-update-icon-cache -q %{_datadir}/icons/hicolor &>/dev/null || :
update-desktop-database %{_datadir}/applications &>/dev/null || :

%files
%{_bindir}/nvibrant-launcher
%{_datadir}/applications/nvibrant-launcher.desktop
%{_datadir}/icons/hicolor/scalable/apps/nvibrant-launcher.svg

%changelog
* Wed Dec 09 2026 slasherliev <slasherliev@localhost> - 0.3.0-1
- Rewrite on GTK4 + libadwaita (native preferences UI).
- Add dithering mode, Night Light, colour scheme and system accent.

* Wed Dec 09 2026 slasherliev <slasherliev@localhost> - 0.2.0-1
- GTK3 one-window UI with presets, dithering and themes.
