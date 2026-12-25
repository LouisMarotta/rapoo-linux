# Roadmap

Each phase ends with a review of safety, tests, docs and binary size. No phase
may weaken the default mock/offline posture without explicit user request.

## Phase 0 — Research and documentation ✅

- Fetch and analyse public AHUB 2.0 bundle; record hashes and findings.
- Clarify WebHID vs WebUSB; document report IDs, legacy frames, SMP/CBOR,
  firmware flows and open questions.
- Extract 108 manifest metadata objects into `catalog.json`.
- Survey OEM UI patterns and define the native design system.
- Write `AGENTS.md`, architecture, security, roadmap, ADRs and references.

Acceptance: docs reviewed, catalog parses, no hardware/network access performed.

## Phase 1 — Shared core, mock CLI and basic native UI ✅ (milestone 0)

- Workspace with `rapoo-core`, `rapoo-cli`, `rapoo-app`; forbidden unsafe.
- Pure codecs for legacy frames, SMP envelope/CRC/chunking, CBOR; unit tests.
- `DemoDevice` with validated mutations and shared domain model.
- `rapoo` CLI: list/info/status/models/dpi/perf/lighting/button/profile/
  protocol/doctor/shell, `--json`.
- `rapoo-hub` native egui shell: device-first layout (DPI, Performance,
  Buttons, Lighting, Firmware, Device), Settings, light/dark, flat widgets,
  Phosphor icon subset, cached device images, headless screenshot support.
- CI workflow, fmt/clippy/test/build clean.

Acceptance: `cargo test --workspace`, `clippy -D warnings`, screenshots at
1100×760, subtle Demo mode label, no HID/network calls.

## Phase 2 — Read-only `hidraw` backend ✅ (user verification pending)

- `rapoo-hidraw` crate using `hidapi` Linux-native backend; enumeration does
  not open devices; matches catalog manifest filters.
- Opens first supported `VT_nrf54L` mouse read-only at startup; falls back to
  demo on failure/permission error.
- Reads profile index, 7 DPI stages/active stage, polling rate, motion sync,
  ripple/angle flags, debounce, sleep, firmware version, battery telemetry.
- `rapoo devices` (no open) and `rapoo read` (read-only) CLI commands.
- Replay-transport unit tests cover snapshot parsing and write verification.
- Manual udev rule in `packaging/udev/70-rapoo-linux.rules`; never installed
  automatically.

Acceptance remaining: user-tested read-only session on their mouse.

## Phase 3 — Validated settings writes (partial)

- Implemented for `VT_nrf54L`: profile switch, DPI stage X/Y + active stage,
  polling rate, motion sync, ripple/angle flags, debounce, sleep.
- GUI edits a draft; Apply + confirmation required; JSON backup saved first;
  every write verified by read-back; errors surface in the status line.
- Not yet: buttons, lighting, macros, restore-from-backup CLI, background I/O
  worker, rollback UI, non-`VT_nrf54L` drivers.
- Tests: replay-transport write frame + read-back verification; no live tests.

Acceptance remaining: user tests writes and backup/restore workflow.

## Phase 4 — Advanced configuration

- Lighting effects/colors, button remapping and macros, profiles, keyboard
  layout, DPI stage editing UI, cross-device settings.
- Model capability matrices derived from manifests; read-only fallback for
  unsupported features.
- Import/export configuration files with schema validation and size limits.
- Pairing guides (read-only status first; pairing commands only if reviewed).

## Phase 5 — Firmware (explicitly opt-in, only on request)

- Hash/signature checks where possible, model identity, bootloader detection,
  recovery instructions, battery/USB checks, staged progress and cancellation
  safety.
- Never enabled by default; never in CI; extensive warnings and backups.
- Not scheduled unless the user explicitly asks after Phases 2–4 are stable.

## Phase 6 — Packaging and polish

- udev rule packaging (opt-in), `.desktop` entry, icon, native packages
  (Arch/AUR, Debian/Ubuntu, Fedora), optional AppImage/Flatpak.
- Tray/background behavior (optional), single-instance, window state.
- Accessibility: AccessKit, keyboard activation for custom widgets, focus
  rings, high-contrast checks.
- Localization (en first; strings extracted), localization-ready UI.
- Performance budget: cold start < 150 ms, idle CPU ~0%, RSS target < 80 MB,
  binary size tracking in CI.
- Supply chain: `cargo deny`/`cargo audit` policy, reproducible builds.

## Immediate next tasks

1. Add replay fixtures for legacy read/write exchanges and SMP header modes.
2. Design `rapoo-hidraw` crate API and udev/consent UX (no code touching
   hardware yet; review with user first).
3. Add keyboard/base demo devices and their tabs to the UI.
4. Add persistence for theme/accent (local XDG file, clearable).
5. Improve accessibility and narrow-window layout.
