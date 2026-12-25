# AGENTS.md — Rapoo Linux

Guidance for coding agents working in this repository. Read this file and the
relevant documents under `docs/` before making changes. Keep this file short,
actionable and up to date.

## Project at a glance

Unofficial, local-first Linux companion for Rapoo HID peripherals, derived from
the public **AHUB 2.0** web driver at <https://hub.rapoo.com>. The goal is a
fast, debloated, secure native desktop app plus a CLI that share one core.

Rust workspace (edition 2024, MSRV 1.95 — required by eframe 0.38):

| Crate | Binary / role |
| --- | --- |
| `crates/rapoo-core` | Shared library: protocol codecs, register map/operations, device catalog, domain model, validation, transport trait, in-memory demo backend. No OS/GUI/network deps. |
| `crates/rapoo-hidraw` | Linux `hidraw` backend (hidapi, pure-Rust native backend), enumeration without opening, read snapshot, explicit validated writes with read-back, JSON backups. |
| `crates/rapoo-battery` | `rapoo-battery` daemon: reads input report `0x07` read-only and republishes battery via `/dev/uhid` as a standard HID Battery Strength device for UPower (GNOME/KDE). Also `status`, `install`, `uninstall`. |
| `crates/rapoo-cli` | `rapoo` CLI, JSON output, offline protocol tools, `rapoo shell` interactive shell. |
| `crates/rapoo-app` | `rapoo-hub` native desktop shell (egui/eframe, glow renderer, no webview). |

**Current state:** shared core, native UI, demo backend, and a Linux `hidraw`
backend for `VT_nrf54L` mice. Startup/reading is read-only; writes happen only
after an explicit Apply + confirmation and save a backup first.

## Absolute safety rules (non-negotiable)

1. **Agents must not touch real hardware.** During development/verification do
   not run `rapoo devices`, `rapoo read`, or `rapoo-hub` without `--demo`; do
   not open, enumerate, read, write or probe `/dev/hidraw*`, `/dev/usb*`,
   `/sys/bus/usb`, usbhid, WebHID/WebUSB or any real mouse/keyboard/dock. The
   user tests real hardware themselves later. Use `--demo` / `RAPOO_BACKEND=mock`
   and mock CLI commands only.
2. **Read-only by default at runtime.** The app may auto-detect and open the
   first supported Rapoo device read-only at startup; if that fails it falls
   back to `DemoDevice`. Enumeration must not open devices. Tests/CI must never
   call `hidapi`/`enumerate`/`open`; use `ReplayTransport` or synthetic data.
3. **Writes require explicit user action.** Never auto-apply settings while
   dragging sliders or on startup. GUI writes happen only via Apply +
   confirmation, after a JSON backup and with read-back verification. Never add
   automatic writes, firmware flashing, factory reset, pairing or admin-mode
   commands from agents, tests, scripts or CI. Firmware flashing is out of scope.
4. **No runtime network access by default.** No telemetry, analytics, ads,
   cloud accounts, WeChat/QR login, auto-update or remote asset loading. The
   official site's `/apiAuth`, `/apiDriver`, `/apiAds`, cnzz and firmware
   download URLs are reference material only. Firmware metadata fetching
   belongs to a later, explicitly opt-in phase.
   **Single explicit exception:** `rapoo assets fetch` (optional Cargo feature
   `assets-fetch`, never in the default build/CI/GUI) downloads public device
   images from the official AHUB CDN into the local cache when the user runs
   it. The GUI only reads cached files; it never downloads.
5. **No `unsafe` code** in workspace crates (`unsafe_code = "forbid"`). Do not
   remove the workspace lint.
6. **Treat vendor data as untrusted input.** Validate lengths, CRC, bounds and
   paths; never trust manifest strings, firmware archives or report lengths.
7. If a task appears to need real hardware access, stop and ask the user.
   Propose a mock, replay fixture or offline codec instead.

## Commands

```bash
# Build / test / lint
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# CLI (mock commands; real-device commands are for the user to test)
cargo run -p rapoo-cli -- --help
cargo run -p rapoo-cli -- list
cargo run -p rapoo-cli -- info
cargo run -p rapoo-cli -- models --kind mouse
cargo run -p rapoo-cli -- protocol encode-read 0x0880
cargo run -p rapoo-cli -- doctor
cargo run -p rapoo-cli -- shell

# Optional local image cache (explicit user-invoked download)
cargo run -p rapoo-cli -- assets status
cargo run -p rapoo-cli --features assets-fetch -- assets fetch
cargo run -p rapoo-cli --features assets-fetch -- assets fetch --model "VT9 MAX V2" --all-colors

# Native UI (always pass --demo during agent work)
cargo run -p rapoo-app -- --demo
cargo run -p rapoo-app -- --demo --page device --tab dpi
cargo run -p rapoo-app -- --demo --page settings --theme dark

# User-only real-device checks (do not run as an agent)
# cargo run -p rapoo-cli -- devices     # enumerate, no open
# cargo run -p rapoo-cli -- read        # open first supported device read-only
# cargo run -p rapoo-battery -- status  # read report 0x07 once (no root)
```

Headless UI screenshot (developer check; never touches HID):

```bash
cargo build -p rapoo-app --features screenshot
env -u WAYLAND_DISPLAY -u DISPLAY LIBGL_ALWAYS_SOFTWARE=1 \
  EFRAME_SCREENSHOT_TO=/tmp/rapoo-home.png \
  xvfb-run -a -s "-screen 0 1440x900x24" \
  ./target/debug/rapoo-hub --demo --page device
```

`EFRAME_SCREENSHOT_TO` requires the `screenshot` feature and the `glow`
renderer. Unset `WAYLAND_DISPLAY`/`DISPLAY` so winit chooses Xvfb's X11 display.

## Architecture and boundaries

Dependency direction is strict: `rapoo-cli` and `rapoo-app` depend on
`rapoo-core`; `rapoo-core` depends on nothing in the workspace.

- `rapoo-core/src/protocol/` — pure codecs. `legacy.rs` (output `0x06` /
  feature `0x08` register transport), `smp.rs` (chunked base64 + CRC-16/XMODEM),
  `cbor.rs` (ciborium helpers). Every frame/codec change needs unit tests.
- `rapoo-core/src/transport/` — narrow synchronous `HidTransport` trait and
  `ReplayTransport` for tests.
- `rapoo-core/src/protocol/registers.rs` + `operations.rs` — `VT_nrf54L`
  profile register map, polling/DPI codecs, legacy request client, telemetry
  parsing.
- `rapoo-hidraw` — hidapi Linux-native backend, report-descriptor collection
  matching, read-only snapshot, explicit `apply_changes` with per-write
  read-back, backups. Real hardware tests are forbidden; use replay tests only.
- `rapoo-battery` — UPower bridge: reads report `0x07` only and creates a
  virtual HID Battery Strength device via `/dev/uhid` (systemd service +
  udev rule under `packaging/`). Never writes to the mouse; unit tests only
  cover descriptor/event byte layouts.
- `rapoo-core/src/catalog.rs` + `data/catalog.json` — embedded metadata for 108
  manifests extracted from the official bundle (86 flagged global), including
  `assets_dir`, `colors`, `current_color` and `layout_image`. Do not add
  vendor images/firmware or the minified JS bundle to this repository.
- `rapoo-core/src/assets.rs` — official CDN URL encoding, cache lookup
  (`~/.cache/rapoo-linux/assets`, `RAPOO_CACHE_DIR` / `RAPOO_ASSET_DIR`) and
  asset filename rules (`thumb_<key>.png`, `func_<key>.png`, `frame-light.png`,
  `frame-dark.png`, `func_base.png`). Pure path/URL logic, no network I/O.
- `rapoo-core/src/model.rs` — shared `DeviceSnapshot` / settings structs.
- `rapoo-core/src/demo.rs` — deterministic `DemoDevice` plus validation.
- `rapoo-cli/src/main.rs` — clap CLI and interactive shell. All commands use
  `DemoDevice`; keep `--json` output stable and machine-readable.
- `rapoo-app/src/app.rs` — state + `Action` enum (Elm-like loop). Views emit
  actions; `RapooApp::apply` validates via core and mutates the demo snapshot.
- `rapoo-app/src/widgets.rs` — hand-drawn vector widgets/icons. No image or
  icon-font assets. Use `Palette` tokens; no hardcoded colors outside
  `theme.rs`.
- `rapoo-app/src/views/` — top bar, Home, Device tabs, Settings. No protocol
  logic in views.
- `rapoo-app/src/textures.rs` — decodes cached PNGs (`png` crate) into egui
  textures; falls back to vector art when the cache is empty. No network I/O.

See `docs/architecture.md` for the full picture.

## Coding standards

- Rust 2024. Public items need doc comments (`missing_docs = "warn"`).
- Errors: use `rapoo_core::Error` (`thiserror`); never panic on user/device
  input. Avoid `unwrap`/`expect` outside tests.
- Keep dependencies minimal. Current: `serde`, `serde_json`, `thiserror`,
  `ciborium`, `base64`, `clap` (CLI), `curl` (optional CLI `assets-fetch`
  feature), `eframe`/`egui`, `egui-phosphor` (subset), `png` (GUI). Justify any
  new dependency in the PR/commit and prefer a small pure-Rust crate.
- CLI and GUI must share validation/domain logic in `rapoo-core`; do not
  duplicate protocol tables or DPI/polling rules.
- GUI: use `Palette` tokens, `widgets::card`, `choice_chip`, `slider_row`,
  `toggle_row`, `info_row`. Keep the UI plain and functional: no marketing
  hero copy, dashboards, galleries, gradients/glass panels or developer
  metadata (driver/protocol/manifest/CLI/stack details) in the app. Keep only
  the subtle top-bar `Demo mode` label until a real backend exists.
- Icons: use the compile-time subsetted **Phosphor** font (`egui-phosphor`,
  `regular` variant) through `widgets::Icon` + `icons::glyph`. Add new glyphs
  to the `egui_phosphor::subset!` list in `crates/rapoo-app/src/icons.rs`.
  Do not hand-draw icons, use emoji, or add image icon assets.
- Keep source files focused; prefer small pure functions and tests.
- Formatting: `cargo fmt --all` before finishing. Clippy `-D warnings` clean.

## Testing and verification

1. `cargo test --workspace` — must pass; no test may call enumerate/open or
   touch real hardware. Use `ReplayTransport` / synthetic sysfs data.
2. Add tests for every new protocol frame, CRC, register codec, validation rule
   or catalog invariant.
3. For UI changes: build with `--features screenshot`, run with `--demo`, capture
   affected pages (light + dark where relevant) under Xvfb, inspect the PNG,
   then remove temporary files. Check text overlap, clipping and consistency at
   the 1100×760 default and 900×620 minimum window sizes.
4. `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
5. Update docs (`docs/protocol.md`, `docs/ui-design.md`, `docs/roadmap.md`) when
   behavior, protocol understanding or UI structure changes.
6. Definition of done: tests pass, lint/fmt clean, no hardware/network calls,
   docs updated, mock labeling preserved.

## Agent workflow

1. Read this file, `docs/README.md`, and the docs relevant to the task.
2. State assumptions and plan a small change; keep the safety rules visible.
3. Implement core logic + tests first, then CLI, then UI.
4. Verify with the commands above; never run anything that opens a device.
5. Update the roadmap/ADRs if a decision or phase changes.
6. Never commit: vendor binaries/firmware, extracted full JS bundles, secrets,
   `analysis/` dumps or anything containing personal device data.

## Documentation map

- `docs/README.md` — index and reading order.
- `docs/reverse-engineering.md` — how the official bundle was analysed, what
  it contains, routes/drivers/APIs, WebHID vs WebUSB clarification.
- `docs/protocol.md` — wire formats, report IDs, command tables, SMP/CBOR,
  firmware flows, open questions.
- `docs/architecture.md` — workspace design, state/action loop, future phases.
- `docs/ui-design.md` — OEM UI survey and our design system/pages.
- `docs/security.md` — threat model, safety rails, future udev/hidraw rules.
- `docs/roadmap.md` — phased plan with acceptance criteria.
- `docs/adr/` — architecture decision records.
- `docs/flatpak.md` — Flatpak feasibility (`--device=all` for hidraw; host
  helper cannot be bundled).
- `docs/references/README.md` — external sources and snapshot hashes.
- `docs/assets/` — screenshots of the native shell.

## Device catalog notes

`crates/rapoo-core/data/catalog.json` holds one object per manifest:
`model`, `kind`, `driver`, `main_control`, `dongle_model`, `vid`, `pids`,
`current_pid`, `transport`, `regions`, `global`, `filters`, `assets_dir`,
`icon`, `layout_image`, `colors`, `current_color`. Asset files are resolved as
`<assets_dir>/thumb_<color>.png` (cards), `func_<color>.png` (mice),
`frame-light.png`/`frame-dark.png` (keyboards), `func_base.png` (docks) and
cached locally, never committed. Source: the static
manifest objects in `index-Cb1PF5vF.js` from
`https://hwsoft.rapoo.com/webdriver/AHUB_WEB/dist/assets/js/`. The site logged
`[manifests] loaded 98/115`; static AST extraction recovered 108 manifest
objects, 86 flagged global (region lists include a vendor typo `globle`).
Keep the JSON schema backward compatible or update `catalog.rs` + tests.

## References (online)

- AGENTS.md conventions: <https://agents.md/>
- Rust project AGENTS.md example: <https://github.com/rust-lang/rust/blob/main/AGENTS.md>
- Microsoft Pragmatic Rust Guidelines: <https://microsoft.github.io/rust-guidelines/>
- Rust API guidelines: <https://rust-lang.github.io/api-guidelines/>
- egui/eframe docs: <https://docs.rs/egui> and <https://docs.rs/eframe>
- Linux hidraw: <https://docs.kernel.org/hid/hidraw.html>
- hidapi: <https://github.com/libusb/hidapi>
- Rapoo protocol prior art:
  - <https://github.com/OpenMouse-Project/mouse-protocol/blob/main/docs/rapoo-vt2.md>
  - <https://github.com/OpenMouse-Project/mouse-protocol/blob/main/docs/rapoo-vt9-pro-testing.md>
  - <https://github.com/pedro3z0/rapoo-software-linux>
- Official web driver analysed: <https://hub.rapoo.com> (assets on
  `hwsoft.rapoo.com/webdriver/AHUB_WEB/dist/`)
