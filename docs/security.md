# Security, privacy and safety

## 1. Threat model

Assets: the user's input devices (bricking risk), device settings, firmware,
host integrity, privacy (no telemetry/account data), and the build supply chain.

Adversaries / failure modes:

- **Malformed or hostile device/manifest data**: oversized lengths, bad CRC,
  truncated reports, crafted firmware archives, path traversal in ZIPs.
- **Accidental bricking**: wrong model identity, partial writes, firmware
  flashing interrupted, factory reset/pairing/admin commands.
- **Privilege misuse**: running as root, broad udev rules, opening devices
  without user intent.
- **Network/privacy**: cloud login, ads, analytics, auto-update, remote assets.
- **Supply chain**: unnecessary dependencies, `unsafe` code, unvetted crates.
- **UI spoofing / confusion**: user thinks mock controls touch hardware.

## 2. Current safety rails (milestone 0)

- Only `DemoDevice` exists; all snapshots have `mocked: true`. No OS/HID crate
  is compiled into the workspace.
- `AGENTS.md` forbids hardware access, network access and risky commands for
  agents, tests and CI.
- Top bar shows a subtle `Demo mode` label with a tooltip; Settings states
  `Demo mode`; firmware controls are disabled and explained. No dashboard or
  technical safety panels clutter the UI.
- Workspace lints: `unsafe_code = "forbid"`, `unwrap_used`/`expect_used` warn;
  errors are typed via `thiserror`, input validation returns errors.
- No network client in the default build, no telemetry, no account, no ads, no
  auto-update. The optional `assets-fetch` CLI feature (not default, not in CI)
  can download public device images when the user runs `rapoo assets fetch`;
  paths are validated (no traversal), writes are restricted to the cache
  directory and files are written via a temporary file + rename. The GUI never
  downloads anything.
- CLI `doctor` reports: hardware backend disabled, `/dev/hidraw` not attempted,
  network/telemetry none.
- No vendor images/firmware/JS bundles are stored in the repository.

## 3. Future hardware access rules (must hold when implemented)

1. **Opt-in twice**: non-default Cargo feature (`hidraw`) and explicit runtime
   flag/consent (e.g. `--backend hidraw` or a UI confirmation). Default remains
   mock.
2. **Read-only first**: open devices read-only or with read/write only when a
   write is explicitly requested; never write during scan/probe.
3. **No root**: use udev rules or `systemd-hwdb`/`uaccess` tags; never run as
   root. Example rule (not installed automatically):

   ```udev
   # /etc/udev/rules.d/70-rapoo-linux.rules
   SUBSYSTEM=="hidraw", ATTRS{idVendor}=="24ae", TAG+="uaccess", MODE="0660"
   ```

   Prefer narrow matching by VID/PID/usage page from the catalog; document how
   to remove it. Do not grant write access to unrelated HID devices.
4. **Enumerate without opening**: read `/sys/class/hidraw/*/device/uevent` and
   match manifest filters; do not open every node to identify it.
5. **Report bounds**: validate every length, offset and CRC; cap allocations
   (e.g. max report 512/4096 bytes); reject unexpected report IDs; never index
   without `get()`.
6. **Serialized worker**: one request queue per device; timeouts and retries
   from `docs/protocol.md`; cancel on disconnect; UI never blocks on I/O.
7. **Writes require**: manifest capability check, model/PID identity check,
   snapshot backup, diff preview, explicit user confirmation, read-back
   verification, and rollback on mismatch. Admin/pairing/factory-reset commands
   stay disabled unless explicitly designed and reviewed.
8. **Firmware flashing stays out of scope** until the above is mature. If ever
   added: hash/signature checks, model identity, bootloader verification,
   recovery instructions, battery/USB checks, no flashing in CI/tests.

## 4. Input validation

- Protocol frames: `Error::Protocol`/`InvalidInput`; CRC check on SMP; length
  field must match envelope; hex parser rejects odd/non-hex input.
- Domain values: DPI 100–26000, polling set, debounce ≤ 32 ms, sleep 1–60 min,
  brightness/speed ≤ 100, colour `#rrggbb`, profiles 0–4, non-empty button
  actions, button slot must exist.
- Catalog: parsed once at startup; invalid embedded JSON fails fast in tests;
  null/unknown values are normalised (e.g. region `null` removed).
- Future firmware/archive handling: reject absolute paths and `..` components,
  require exactly one `.bin`, enforce size limits, verify hashes.

## 5. Supply chain and build

- Minimal dependencies (see `AGENTS.md`). Prefer pure-Rust crates; review
  transitive crates before adding features like HTTP, archive extraction or
  async runtimes.
- `Cargo.lock` is committed for binaries/workspace.
- CI runs `fmt --check`, `clippy -D warnings`, `test`, `build` with no
  privileged/hardware steps. Consider `cargo audit`/`cargo deny` in CI once a
  policy is chosen.
- Release profile strips symbols, thin LTO, `panic = "abort"`.
- `unsafe_code = "forbid"` in workspace crates.

## 6. Privacy

- No network calls by default, no telemetry, no analytics, no ads, no login,
  no WeChat/QR binding, no auto-update checks. The only exception is the
  explicit `rapoo assets fetch` command (optional feature) downloading public
  device images into the local cache; no account or device data is sent.
- UI state is in memory only; no files are written in milestone 0. When
  persistence is added it should stay local (e.g. XDG config dir) and be
  documented/clearable.
- No vendor firmware or minified JS is redistributed; only metadata extracted
  for interoperability.

## 7. Reporting

This is an unofficial project. For security issues in this code, open a private
report to the maintainers once a repository host is configured. For issues in
Rapoo hardware/firmware, contact Rapoo support — do not test risky commands on
devices you cannot recover.
