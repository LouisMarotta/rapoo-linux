# Flatpak feasibility

## Short answer

Packaging `rapoo-hub` as a Flatpak is **technically possible**, but the stock
sandbox cannot access `/dev/hidraw*` with the normal USB/input device grants.
It requires `--device=all`, which is a broad permission and is unlikely to be
accepted on Flathub. The `rapoo-battery` UPower bridge (systemd + udev +
`/dev/uhid`) cannot live inside a Flatpak and must remain a host package.

## What Flatpak exposes

From the Flatpak documentation and current behaviour (verified against
Flatpak 1.18.6):

- `--device=usb` exposes `/dev/bus/usb` only, not `/dev/hidraw*`.
- `--device=input` exposes `/dev/input` only.
- `--device=dri` exposes `/dev/dri` (needed for OpenGL/egl).
- `/dev/hidraw*` is only visible inside the sandbox with **`--device=all`**.
- `/dev/uhid` (needed to publish a virtual battery) is also host/root-level
  infrastructure; creating the device is not useful without a host udev rule
  and UPower seeing the host kernel device.

There is currently no XDG portal for raw HID/hidraw. So a Flatpak build can
either:

1. Run in **demo mode** with no hardware access (does not need `--device=all`),
   or
2. Use `--device=all` to open hidraw and configure the mouse.

## Blocker for Flathub

Flathub review generally rejects broad device access such as
`--device=all` unless there is no safer alternative. Because raw HID has no
portal, a full-featured Flathub submission is not realistic today. A
self-hosted Flatpak repository or local install works.

## What cannot be bundled

- `rapoo-battery` service: installs `/etc/systemd/system/rapoo-battery.service`
  and `/etc/udev/rules.d/60-rapoo-battery.rules`, and needs `/dev/uhid` plus
  host udev to make UPower/GNOME/KDE show the battery. Flatpak apps cannot
  install system services or udev rules.
- udev rules for hidraw access (`70-rapoo-linux.rules`) similarly belong on
  the host.

Users who want both a Flatpak GUI and KDE/GNOME battery integration would
install the regular `rapoo-battery` helper on the host.

## Build notes (if attempted locally)

- Runtime: `org.freedesktop.Platform` (e.g. 25.08), SDK
  `org.freedesktop.Sdk`, and `org.freedesktop.Sdk.Extension.rust-stable`.
- Cargo dependencies must be vendored for offline builds using
  `flatpak-cargo-generator.py` from `flatpak-builder-tools`:
  ```bash
  python3 flatpak-cargo-generator.py Cargo.lock -o cargo-sources.json
  ```
- Build only the GUI binary:
  `cargo build --release -p rapoo-app --locked`, install `rapoo-hub`.
- Suggested `finish-args`:
  ```yaml
  finish-args:
    - --share=ipc
    - --socket=fallback-x11
    - --socket=wayland
    - --device=dri
    - --device=all            # required for /dev/hidraw*; Flathub blocker
    - --filesystem=xdg-cache/rapoo-linux:ro  # optional cached device images
    - --talk-name=org.freedesktop.portal.Desktop  # if file dialogs are added later
  ```
- The app makes no network requests; the asset cache is read from
  `$XDG_CACHE_HOME/rapoo-linux` (the host helper/CLI can populate
  `~/.cache/rapoo-linux`, exposed read-only by the filesystem grant above).

## Recommendation

Ship the release tarball first. Treat Flatpak as a **demo/read-only GUI**
option unless the project is willing to ship `--device=all` outside Flathub,
and keep `rapoo-battery` + udev rules in the host package.
