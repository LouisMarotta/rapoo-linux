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

## 2. Current safety rails

- `rapoo-hidraw` can enumerate Rapoo HID collections without opening them and
  open the first supported `VT_nrf54L` device read-only at startup (feature
  reads + short telemetry poll). If anything fails, the app falls back to the
  in-memory `DemoDevice`.
- Settings edits are a draft only; writes happen solely through Apply +
  confirmation, after a JSON backup, with read-back verification. Buttons,
  lighting, firmware, factory reset, pairing and admin mode are not written.
- The user tests real hardware; agents/CI use `--demo` and replay tests only.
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

## 3. Hardware access rules (current implementation)

1. **Explicit demo escape hatch**: `--demo` or `RAPOO_BACKEND=mock` skips all
   hardware access; default runtime auto-detects and opens a supported device
   read-only.
2. **Read-only startup**: no writes during scan, open or snapshot read; writes
   only via explicit Apply + confirmation.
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
8. **Firmware flashing stays out of scope.** Buttons/lighting writes are not
   implemented for real devices yet. Current I/O is synchronous with short
   timeouts (a background worker is future work).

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

## 6b. UPower battery bridge

`rapoo-battery` is a read-only helper: it opens the hidraw interface only to
read input report `0x07`, never sends output/feature reports. It creates a
virtual HID battery via `/dev/uhid`, which is root-only because any writer
could create fake input devices. The installed systemd unit is sandboxed
(`DevicePolicy=closed`, only `/dev/uhid` and `char-hidraw`, no capabilities,
no network, no home access, `ProtectSystem=strict`, `NoNewPrivileges=yes`).
The udev rule tags only the virtual `inputN` node as a mouse, not `eventN`,
so libinput does not see a pointer. `sudo rapoo-battery uninstall` removes the
service, rule and binary.

## 7. Reporting

This is an unofficial project. For security issues in this code, open a private
report to the maintainers once a repository host is configured. For issues in
Rapoo hardware/firmware, contact Rapoo support — do not test risky commands on
devices you cannot recover.
