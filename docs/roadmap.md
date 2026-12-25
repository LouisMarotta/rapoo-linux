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

## Phase 2 — Read-only `hidraw` backend (next, opt-in)

- New feature `hidraw` (non-default) + explicit `--backend hidraw` / UI consent.
- Enumerate `/sys/class/hidraw` without opening; match catalog filters.
- Implement `HidTransport` with hidraw; report-ID inclusion handling; timeouts
  and request worker with serialized queue.
- Read-only operations: GetInfo/version, battery (input report 0x07 + 0xaa
  query where applicable), DPI stages, polling, debounce, sleep, sensor flags,
  device identity, config names.
- `ReplayTransport` fixtures from hex transcripts; no live device tests.
- UI: real device cards, read-only badges, disconnect handling; mock remains
  default.
- Document udev rule installation as manual, reversible.

Acceptance: with feature disabled, no HID crate compiled; with it enabled,
tests use replay only; manual user-verified read-only session on one model
(recorded in docs) without any write frames. **Requires explicit user consent.**

## Phase 3 — Validated settings writes

- Per-driver read-modify-write codecs, capability gating from manifests.
- Automatic JSON backup before first change; restore command; diff preview;
  confirmation; read-back verification; rollback on mismatch.
- CLI write commands require `--allow-hardware-write` (and confirmation);
  GUI uses explicit confirm dialogs.
- Guard rails: refuse admin/pairing/factory-reset unless separately designed;
  refuse writes when model/PID does not match manifest.
- Tests: golden frames + replay round trips + error paths.

Acceptance: backups/restore tested, dry-run default, no unvalidated writes,
safety docs updated.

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
