# Rapoo Linux

Unofficial, local-first Linux companion for Rapoo mice, keyboards and docks —
a native Rust reimplementation inspired by the public **AHUB 2.0** web driver at
[hub.rapoo.com](https://hub.rapoo.com).

> **Real-device support (read-only startup, explicit Apply).** On Linux the app
> opens the first supported Rapoo `VT_nrf54L` mouse read-only and shows its
> current settings. Nothing is written until you press **Apply** and confirm;
> a JSON backup is saved first and every write is verified by read-back.
> Use `--demo` to force the in-memory demo device. See
> [docs/roadmap.md](docs/roadmap.md) and [docs/security.md](docs/security.md).

![Device settings](docs/assets/device-dpi-light.png)

## What is here

- **`rapoo-core`** — shared library: protocol codecs (legacy register frames,
  SMP/CBOR envelope, CRC-16/XMODEM), embedded catalog of 108 device manifests,
  domain types, validation and a deterministic demo backend.
- **`rapoo` CLI** — mock device commands, catalog browser, offline protocol
  encoder/decoder, diagnostics and an interactive `rapoo shell`.
- **`rapoo-hub` GUI** — fast native desktop shell written in Rust with
  egui/eframe and a subset of Phosphor icons. No Electron, no WebView, no JS,
  no telemetry, no account.
- **Docs** — reverse-engineering notes, protocol reference, architecture, UI
  study, security model, ADRs and roadmap. Start with
  [docs/README.md](docs/README.md) and [AGENTS.md](AGENTS.md).

## Quick start

```bash
cargo build --workspace
cargo test --workspace

# Native desktop app (mock backend only)
cargo run -p rapoo-app

# CLI
cargo run -p rapoo-cli -- --help
cargo run -p rapoo-cli -- list
cargo run -p rapoo-cli -- models --kind mouse
cargo run -p rapoo-cli -- protocol encode-read 0x0880
cargo run -p rapoo-cli -- doctor
cargo run -p rapoo-cli -- shell
```

Screenshots of the current UI are in [docs/assets](docs/assets).

## Device images

The manifest's `ui.assetsDir` and `ui.colors.series[].key` drive the official
image names (`thumb_<key>.png`, `func_<key>.png`, `frame-light.png`, ...). The
app loads them from a local cache (`~/.cache/rapoo-linux/assets`) and falls
back to vector artwork when the cache is empty. The default build performs no
network I/O; an optional, explicit CLI command fills the cache:

```bash
cargo run -p rapoo-cli -- assets status
cargo run -p rapoo-cli --features assets-fetch -- assets fetch
```

The downloaded images are not stored in this repository.

## Using a real mouse

- Supported today: `VT_nrf54L` mice (most catalog models). Startup reads
  profile, DPI, polling, motion sync, ripple/angle flags, debounce, sleep and
  battery telemetry. Buttons and lighting are not written for real devices yet.
- If the app shows **Demo mode** because of a permission error, install the
  udev rule manually (never done automatically):

  ```bash
  sudo cp packaging/udev/70-rapoo-linux.rules /etc/udev/rules.d/
  sudo udevadm control --reload-rules && sudo udevadm trigger
  # then unplug and replug the mouse
  ```

- Test later with read-only commands first:

  ```bash
  cargo run -p rapoo-cli -- devices   # enumerate (does not open)
  cargo run -p rapoo-cli -- read      # read current state (no writes)
  cargo run -p rapoo-app              # GUI; Apply opens a confirmation dialog
  ```

- Backups are written to `~/.local/share/rapoo-linux/backups/`.
- Force demo mode with `cargo run -p rapoo-app -- --demo` or
  `RAPOO_BACKEND=mock`.

## Battery in GNOME/KDE (UPower)

KDE's Power & Battery widget / Info Center and GNOME Settings → Power → Devices
read peripheral batteries from UPower. Rapoo's vendor report `0x07` is not
visible to UPower, so `rapoo-battery` reads it (read-only) and republishes the
percentage and charging state through a virtual HID Battery Strength + Battery
System Charging device via `/dev/uhid`. The kernel
creates a `power_supply` device and UPower lists it as a mouse battery.

```bash
# read current battery once (no root)
rapoo-battery status

# install binary, sandboxed systemd service and udev rule (root)
sudo target/release/rapoo-battery install

# check
upower -d | grep -A 12 "Rapoo"
systemctl status rapoo-battery

# remove everything again
sudo rapoo-battery uninstall
```

`upower -d` should list `Rapoo VT2` as type `mouse`, with `state: charging`
while plugged in. KDE shows it in the Power & Battery widget / Info Center → Energy. GNOME shows it in Settings → Power →
Devices (the GNOME top bar needs an extension to show peripheral batteries).
The daemon only reads report `0x07`; it never changes mouse settings.

## Safety

- Read-only startup; no settings are changed on the fly. Writes happen only
  after Apply + confirmation, with backup and read-back verification.
- No firmware flashing, factory reset, pairing or admin commands.
- No cloud login, no ads, no analytics, no auto-update. The only
  network-capable code is the optional `assets-fetch` CLI feature invoked
  explicitly by the user.
- Workspace crates forbid `unsafe`.
- A future `hidraw` backend must be opt-in, read-only first, feature-gated and
  covered by replay fixtures before any write support is considered.

## Release artifacts

Tagging a release (`git tag v0.1.0 && git push --tags`) or running the
`Release` workflow manually builds and uploads:

- `rapoo-linux-<version>-linux-x86_64.tar.gz`
- the corresponding `.sha256`

The archive contains `bin/rapoo`, `bin/rapoo-hub`, `bin/rapoo-battery`, the
udev/systemd files under `packaging/`, and the README/NOTICE/LICENSE.

Flatpak feasibility and limitations are documented in
[docs/flatpak.md](docs/flatpak.md): the GUI can be packaged only with
`--device=all` for hidraw (not Flathub-friendly), and `rapoo-battery` must stay
a host service.

## Status

- [x] Reverse-engineer the public AHUB 2.0 bundle (see
      [docs/reverse-engineering.md](docs/reverse-engineering.md))
- [x] Document the HID protocol and open questions
      ([docs/protocol.md](docs/protocol.md))
- [x] Workspace, shared core, mock CLI + native shell, basic UI
- [ ] Read-only Linux `hidraw` backend behind an explicit feature flag
- [ ] Validated settings writes with backups and rollback
- [ ] Firmware updates (explicitly opt-in, out of scope for now)

## License / disclaimer

MIT OR Apache-2.0. This is an unofficial community project, not affiliated with
or endorsed by Rapoo. Product names are used only for interoperability.
