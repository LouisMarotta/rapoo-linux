# Architecture

## 1. Goals and non-goals

Goals: one shared Rust core for CLI and native GUI; fast startup; small
dependency surface; no webview/Electron; no runtime network; safe defaults;
protocol logic that is pure and testable offline; a UI that mirrors the useful
parts of OEM device software without bloat.

Non-goals (milestone 0): real HID I/O, firmware flashing, cloud accounts, ads,
analytics, auto-update, Windows/macOS builds.

## 2. Workspace

```text
rapoo-linux/
├── AGENTS.md                 agent rules + safety rails
├── Cargo.toml                workspace, lints, profiles
├── docs/                     research, protocol, design, security, ADRs
├── crates/
│   ├── rapoo-core/           shared library (no OS/GUI/network deps)
│   │   ├── data/catalog.json 108 manifests metadata (embedded)
│   │   └── src/
│   │       ├── protocol/     legacy.rs, smp.rs, cbor.rs, mod.rs
│   │       ├── transport/    HidTransport trait + ReplayTransport
│   │       ├── catalog.rs    embedded catalog + stats/filter
│   │       ├── assets.rs     CDN URL + local cache path rules
│   │       ├── model.rs      DeviceSnapshot, settings structs
│   │       ├── demo.rs       DemoDevice + validation
│   │       └── error.rs      Error/Result
│   ├── rapoo-cli/            `rapoo` binary (clap + shell REPL)
│   └── rapoo-app/            `rapoo-hub` binary (egui/eframe)
│       └── src/
│           ├── app.rs        AppState, Action, eframe::App
│           ├── theme.rs      Palette tokens + style application
│           ├── icons.rs      Phosphor subset + semantic icon mapping
│           ├── textures.rs   cached PNG -> egui texture loading
│           ├── widgets.rs    Phosphor-backed icons + custom widgets
│           └── views/        top bar, home, device, settings
└── .github/workflows/ci.yml  fmt + clippy + test + build (no hardware)
```

Dependency direction: `rapoo-cli` → `rapoo-core`, `rapoo-app` → `rapoo-core`.
`rapoo-core` has no workspace dependencies and no `std::fs`/network usage.

## 3. Core design

### Protocol layer

Pure functions and small types:

- `protocol::legacy`: constants (report IDs, ack values, link bytes), frame
  builders (`read_request`, `write_request`), reply parser accepting buffers
  with or without the report ID.
- `protocol::smp`: CRC-16/XMODEM, length/CRC envelope, base64 wire frame,
  extraction from a stream, 30-byte output-report chunker.
- `protocol::cbor`: thin `ciborium` wrappers.
- `protocol::{hex, parse_hex}`: debugging/CLI helpers.

Every codec has unit tests and returns `Error::Protocol`/`Error::InvalidInput`
instead of panicking. No I/O.

### Transport boundary

```rust
pub trait HidTransport {
    fn info(&self) -> &DeviceInfo;
    fn send_output_report(&mut self, report_id: u8, data: &[u8]) -> Result<()>;
    fn send_feature_report(&mut self, report_id: u8, data: &[u8]) -> Result<()>;
    fn get_feature_report(&mut self, report_id: u8) -> Result<Vec<u8>>;
    fn read_input_report(&mut self, timeout_ms: u16) -> Result<Option<(u8, Vec<u8>)>>;
}
```

`ReplayTransport` queues feature/input replies and records output/feature
writes for tests. The real backend is deliberately absent in milestone 0.

### Device catalog

`Catalog` parses `data/catalog.json` with `include_str!` at first use
(`LazyLock`). Fields: `model`, `kind`, `driver`, `main_control`,
`dongle_model`, `vid`, `pids`, `current_pid`, `transport`, `regions`, `global`,
`filters`. `Catalog::filter(kind, include_regional, query)` and `stats()` back
the CLI and UI.

### Assets and cache

`assets.rs` maps catalog metadata to official asset paths/URLs
(`encode_segment`, `asset_url`, `thumb_relative`, `device_relative`,
`fetch_candidates`) and validates cache-relative paths against traversal. The
cache root defaults to `$XDG_CACHE_HOME/rapoo-linux` (`~/.cache/rapoo-linux`)
with `<root>/assets/<manifest path>` layout; `RAPOO_CACHE_DIR` overrides the
root and `RAPOO_ASSET_DIR` adds a read-only lookup directory. No network code
lives in `rapoo-core` or the GUI; the optional CLI feature `assets-fetch`
performs explicit user-invoked downloads.

### Domain + demo

`DeviceSnapshot` is the single read model used by the CLI and GUI: identity,
connection, battery, profile, DPI, performance, lighting, buttons, firmware,
and `mocked`. `DemoDevice` wraps a snapshot (`VT9 MAX V2`, receiver PID
`0x1b08`) and exposes validated mutators (`set_dpi_stage`, `set_polling_rate`,
`set_light_color`, `set_button_action`, ...). Validation lives here so CLI and
GUI behave identically.

## 4. CLI

- `clap` derive, global `--json` and `--regional`.
- Commands: `list`, `info`, `status`, `models`, `dpi`, `perf`, `lighting`,
  `button`, `profile`, `protocol` (encode/decode/smp), `doctor`, `shell`.
- All state is in memory per invocation; `shell` keeps one `DemoDevice` for the
  session. This is documented in `--help` and `doctor`.
- `doctor` reports safety posture and catalog stats without touching `/dev`.

## 5. Native GUI

### State / action loop

```text
frame:
  Palette::new(theme, accent) + theme::apply_style if changed
  CentralPanel → draw_background → top_bar → ScrollArea → page view
  views take &AppState + &Palette and push Action values
  after painting: for action in actions { RapooApp::apply(action) }
```

Views never mutate state directly; `RapooApp::apply` calls `DemoDevice`
methods, which validate and update the snapshot. This mirrors a command queue
and makes it easy to move actions onto a worker thread later.

### Rendering

- `eframe` with `glow` renderer, X11 + Wayland features, default fonts, no
  wgpu (smaller dependency tree / binary for this milestone).
- All chrome is hand-painted: glass cards, pills, sliders, switches, mouse
  illustration, background glows. Icons use a compile-time subset of
  [Phosphor](https://phosphoricons.com/) via `egui-phosphor` (only the ~25
  glyphs referenced in `icons.rs` are embedded), so there is no external icon
  font or image icon set.
- Cached device PNGs (`thumb_<key>.png`, `func_<key>.png`) are decoded with the
  pure-Rust `png` crate into egui textures at startup; missing files fall back
  to the vector mouse artwork. The home gallery shows a few featured models.
- Theme/accent changes update the egui style and the palette in one place.
- Default window 1240×800, minimum 1000×660; content scrolls vertically.

### Debloat choices

- No Electron/Chromium/WebView, no JS runtime, no HTTP client, no image/font
  asset pipeline, no icon font, no state-persistence crate yet.
- `[profile.release]`: `opt-level = "s"`, thin LTO, one codegen unit, `panic =
  "abort"`, `strip = true`.
- Workspace `unsafe_code = "forbid"`; `unwrap_used`/`expect_used` are warnings.

## 6. Future hardware backend (not implemented)

Planned design, to be built only in a later phase and only with explicit user
consent:

1. New crate `rapoo-hidraw` (or a module gated by non-default feature
   `hidraw`) implementing `HidTransport` using the kernel hidraw API (pure-Rust
   `hidraw` crate or direct ioctls; evaluate both).
2. Enumeration reads `/sys/class/hidraw/*/device/uevent` for VID/PID and matches
   `Catalog` filters (`usage_page`, `usage`). No device is opened during scan.
3. Read-only mode first: open with read/write only when the user requests a
   write; support `HIDIOCGFEATURE`/`HIDIOCSFEATURE`/`HIDIOCGINPUT` and handle
   report-ID inclusion differences.
4. Serialized request worker with the observed timeouts/retries; cancellable
   from the UI; no blocking on the render thread.
5. udev rules installed only on explicit user action; never run as root.
6. Write operations require: capability check from manifest, model identity
   verification, automatic backup, dry-run diff preview, explicit confirmation,
   read-back verification, and rollback.
7. Firmware flashing stays out of scope until the above is mature and the user
   explicitly asks for it.

## 7. Testing strategy

- Unit tests for codecs, validation, catalog and demo.
- `ReplayTransport` for future scripted exchanges.
- Offline fixture captures (hex transcripts) before any real-device phase.
- GUI verified by headless screenshot under Xvfb (`--features screenshot`),
  never by opening hardware.
- CI: `fmt --check`, `clippy -D warnings`, `test`, `build`; no privileged steps.

## 8. Extending

- **Add a protocol codec:** add pure functions + tests in
  `rapoo-core/src/protocol`, document in `docs/protocol.md`, expose via
  `rapoo protocol ...`.
- **Add a manifest:** append to `catalog.json` following the schema, update
  catalog tests/docs. Do not copy vendor artwork.
- **Add a device tab:** add variant to `DeviceTab`, sidebar entry, view
  function emitting actions, and apply logic; keep core validation.
- **Add a dependency:** justify it, check license/maintenance, prefer
  `default-features = false`, update `AGENTS.md` if the list changes.
