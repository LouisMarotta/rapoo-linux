# Rapoo Linux

Unofficial, local-first Linux companion for Rapoo mice, keyboards and docks —
a native Rust reimplementation inspired by the public **AHUB 2.0** web driver at
[hub.rapoo.com](https://hub.rapoo.com).

> **Milestone 0 — planning + basic UI.** This build only renders an in-memory
> demo device. It never opens `/dev/hidraw`, never sends USB/HID reports, and
> makes no network requests. See [docs/roadmap.md](docs/roadmap.md).

![Home dashboard](docs/assets/home-light.png)

## What is here

- **`rapoo-core`** — shared library: protocol codecs (legacy register frames,
  SMP/CBOR envelope, CRC-16/XMODEM), embedded catalog of 108 device manifests,
  domain types, validation and a deterministic demo backend.
- **`rapoo` CLI** — mock device commands, catalog browser, offline protocol
  encoder/decoder, diagnostics and an interactive `rapoo shell`.
- **`rapoo-hub` GUI** — fast native desktop shell written in Rust with
  egui/eframe. No Electron, no WebView, no JS, no telemetry, no account.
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

Screenshots of the basic UI are in [docs/assets](docs/assets).

## Safety

- Default and only backend: `DemoDevice` (in-memory, `mocked: true`).
- No hardware access, no firmware flashing, no cloud login, no ads, no
  analytics, no auto-update.
- Workspace crates forbid `unsafe`.
- A future `hidraw` backend must be opt-in, read-only first, feature-gated and
  covered by replay fixtures before any write support is considered.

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
