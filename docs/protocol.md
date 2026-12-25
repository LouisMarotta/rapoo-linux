# Protocol reference

Derived from the AHUB 2.0 bundle plus the public prior art listed in
[references/README.md](references/README.md). The current Rust implementation
covers the pure codecs marked ✅; everything else is documentation for future,
opt-in phases. **No code in milestone 0 sends any of these frames to hardware.**

Status labels:

- ✅ implemented and unit-tested in `rapoo-core`
- 📄 documented from the bundle, not implemented
- ⚠️ inferred or needs offline fixture / user-verified hardware confirmation

## 1. Conventions

- Report IDs below exclude the report ID byte itself, matching WebHID
  (`sendReport(id, data)`). Linux hidraw buffers normally start with the report
  ID; our parsers accept both forms where relevant.
- `u16`/`u32` are little-endian unless stated otherwise.
- Vendor ID is `0x24ae` (9390) for all catalogued Rapoo devices.
- HID collection filters in manifests use usage page `0xff00` (65280) with
  usages such as `2` (default), `14` (update) or `1` (updateWCH).

## 2. Legacy register transport (most mice, bases, Telink keyboards)

Used by `VT_nrf54L`, `VT_nrf54L_Base`, `Telink_Base`, `TelinkKeyboard` and
related drivers. ✅ frame codec, 📄 register map.

| Direction | Report | Notes |
| --- | --- | --- |
| Request | Output `0x06` | read/write frame below |
| Reply | Feature `0x08` | `0x01` OK, `0x02` busy; data at offset 4 |
| Telemetry | Input `0x07` | battery percent at offset 7 (prior art) |
| Firmware / SMP | Output `0x09` | chunked SMP channel, see §5 |

Frame layout (first byte is the **link byte**):

```text
read : [link, 0xa4, length, addr0, addr1, addr2, addr3]
write: [link, 0xa5, length, addr0, addr1, addr2, addr3, data...]
```

- `link` = `0xff` wired, `0xa5` 2.4 GHz receiver (vendor code compares the
  connection byte against `165`/`0xa5`).
- `addr` is a 32-bit little-endian register address; the write frame pads the
  address to 4 bytes even for shorter addresses.
- `length` is the number of register bytes (1 byte; maximum 255).

Rust API (`rapoo_core::protocol::legacy`):

```rust
let frame = read_request(0xFF, 0x0880, 4);
// [ff, a4, 04, 80, 08, 00, 00] on output report 0x06
```

Feature reply layout (after removing optional report ID `0x08`):

```text
[status, cmd/status?, length?, 0, data0, data1, ...]
 ^ offset 0: 0x01 = OK, 0x02 = busy
 ^ offset 4: register data
```

The vendor read helper polls feature report `0x08` every 1 ms (wired) or 10 ms
(wireless), retries up to 5 times with a 3 s timeout, and treats `0x02` as busy
(then waits ~100 ms). The older JS path (`sendAndGetFeatureData`) uses output
report `6` and feature `8`, waits 100 ms on `data[0] == 2`, and retries up to 5
times.

### Known register map (profile 0, from public VT2/VT9 measurements)

Add `0x400 × profile_index` for other onboard slots.

| Address | Size | Meaning |
| --- | ---: | --- |
| `0x0880` | 4 | Polling rate: `[0]` on 2.4 GHz, `[2]` wired (e.g. `0x82` = 4000 Hz) |
| `0x0884` | 4 | Lift-off selector / motion sync flags |
| `0x0888` | 16 | Seven little-endian X DPI stages + trailing stage byte |
| `0x08c8` | 16 | Seven little-endian Y DPI stages |
| `0x0896` | 1 | Highest enabled DPI stage (zero-based) |
| `0x0898` | 1 | Active DPI stage (zero-based) |
| `0x08c0` | 1 | Press debounce index / ms |
| `0x08c1` | 1 | Release debounce |
| `0x08c2` | 1 | Sleep timeout in minutes |
| `0x08c3` | 1 | Ripple / angle-snap disable bits (bits 0 and 1) |
| `0x08c4` | 4 | Signed sensor angle offset |

These addresses are **model-family specific**; the bundle also carries dynamic
address maps per manifest (`Te(...)` helper and `l1.*` tables), and some newer
models use a different base offset. Do not hardcode them as universal.

Other commands observed in the bundle (`Co`/`to`):

| Command | Bytes | Meaning |
| --- | --- | --- |
| read EEPROM | `[0xa4]` | block read |
| write EEPROM | `[0xa5]` | block write |
| battery query | `[0xaa]` | newer generation; response carries percentage |
| firmware version | `[0xa3, 0xb0]` | variant |
| factory init | `[0xad]` | factory reset (dangerous) |
| pairing status | `[0xa1, 0x01]` | query pairing |
| exit pairing | `[0xa1, 0x84]` | leave pairing mode |
| read receiver RF | `[0xa3, 0xa4]` | receiver RF address |

## 3. Telink keyboard control variant

Observed in `TelinkKeyboard` (e.g. A83 Air / ESK family). 📄

| Direction | Report |
| --- | --- |
| Request | Output `0xba` (186) |
| Reply | Feature `0x08`, status `0x01` OK / `0x02` busy |
| Payload | fixed 31-byte control block (`Uo.controlPayloadByteLength`) |

Command bytes from the bundle:

| Byte(s) | Meaning |
| --- | --- |
| `0xa0` | enter receiver pairing mode (`[0xa0, 0x81, 0x02, 0xff, 0xff, pid_lo, pid_hi]`) |
| `0xa1` | query receiver pairing state (`[0xa1, 0x01]` or `[0xa1, 0x84]`) |
| `0xa9` | read receiver firmware version |
| `0xa3` | read keyboard firmware version |
| `0xa8` | enter keyboard firmware update |
| `0xb1` | enter receiver firmware update |
| `0xa4` / `0xa5` | read / write EEPROM block (prefixed by connection byte) |
| `0xa6` | add config |
| `0xae` | delete config |
| `0xaf` | delete lighting |
| `0xad` | factory reset |
| `0xb8` + magic `de c2 b1 a0` | enter admin mode |
| `0xb9` | exit admin mode |

Admin/factory/pairing commands are intentionally **not implemented**; they are
listed so the documentation is complete and so future code can explicitly deny
them in read-only mode.

## 4. Other driver variants

| Driver | Report / ACK | Notes |
| --- | --- | --- |
| `VT_CH584`, `CH585M` | output `6`, feature `7`, busy `2`, ok `1` | WCH serial updater variant; chunks up to 512 bytes |
| `H20` (Nordic) | output report `6`, high-speed packet | firmware commands `[op, 0, ...]`; ⚠️ exact framing needs fixtures |
| `GCOME_AP` | manifest filters `usagePage 1 usage 0` default, bootloader `0xff00:0001` | uses its own AP command path; factory/bootloader update |
| `LM20RT`, `CH315`, `Telink3228C/8273/8373` | per-manifest config | capabilities vary; not analysed in depth |

## 5. SMP / CBOR channel

Used for newer firmware/control traffic and encoded with `cbor-x` in the bundle
(imported functions `Gw` = CBOR encode, `Zw` = CBOR decode; wrapped as `Ii`/`I3`).
✅ envelope + CRC + chunking + CBOR helpers.

### 5.1 Wire frame

```text
marker (2 bytes) | base64( [len_hi, len_lo, body..., crc_hi, crc_lo] ) | 0x0a
```

- Markers: `[0x06, 0x09]` (primary) and `[0x04, 0x14]` (secondary path).
- `len` = body length + 2 (big-endian `u16`).
- `crc` = CRC-16/XMODEM (poly `0x1021`, init `0x0000`, no reflection, xorout 0)
  over `body`, appended big-endian. Reference vector: `crc16("123456789") = 0x31c3`.
- The bundle base64-encodes the envelope, prepends the marker, appends newline,
  then splits the resulting byte stream into 30-byte chunks.

### 5.2 Output report chunking

Each chunk is sent on output report `0x09` with payload:

```text
[chunk_len + 1, sequence, chunk_bytes...]   // chunk_bytes <= 30, sequence mod 255
```

The decoder scans a stream for a marker, collects until newline, base64-decodes,
validates length and CRC. Rust API:

```rust
let wire = smp::encode_wire(smp::PREFIX_MAIN, b"hello")?;
let chunks = smp::chunk_for_output_reports(&wire, 0);
let payload = smp::decode_wire(&wire)?;
```

### 5.3 Command message header (inferred)

A second path (`py`/`lu` classes in the bundle) wraps CBOR command payloads in
an 8-byte header before SMP encoding:

```text
[0x0a, 0, len_lo, len_hi, 0, 0x01, seq, 0x01, cbor_payload...]
```

The first byte combines type bits (`0x08 | 0x02`), and mode/sequence bytes vary
per operation (e.g. mode `1` for upload, `0` for image query, `5` for reset).
This header is **not yet implemented**; it needs fixture captures to confirm
each mode.

### 5.4 `enterUpdateMode` exchange

The bundle uses `sendAndGetFeatureData(6, [0xff, 0xa8, 0x01])` (some paths use
`[0xff, 0xa8]`) which sends on output report `6` and polls feature report `8`
until `data[0] != 2`; one path also inspects byte 3 of feature report `9` for
the SMP ack. Treat this as ⚠️ until a replay fixture confirms the exact byte
positions.

## 6. Firmware update flows (documented only — disabled)

All firmware operations are **out of scope** in milestone 0 and require explicit
user opt-in later. They are listed for architecture/security planning.

1. **WCH serial bootloader** (`dy` class): enter update mode on output report
   `0x06` with `[0xff, 0xa8]`; then use output report `0x00` with 512-byte
   buffers: `0x81` erase, `0x80` write (32-byte chunks), `0x82` verify, `0x83`
   end. Waits 5 ms between writes.
2. **WCH boot command sequence** (`writeCommondToBoot`): magic command bytes
   `[op, 0, ...]` on a high-speed packet (erase/boot/verify/reset); Nordic
   write length is 48? (bundle constant) with 1.5 s waits at block boundaries.
3. **SMP / CBOR upload** (`py` class): CBOR upload object
   `{len, sha, off, data, ...}` in `len/CRC` frames; image info query with byte
   `0xa0`; final `{hash, confirm: true}`; reset with `{force: true}`.
4. **P5/P6 OTA** (`f8`/`CT`): 24-byte header + declared length, padded to 16-byte
   alignment; start frame, 16-byte data frames, end frame; status byte must be 0.
5. **Base staged updates**: WCH / Nordic / screen modules prepared from
   `version.json` entries, executed sequentially with progress events.

Risk controls planned for a future phase: explicit confirmation, model/manifest
identity check, firmware signature/hash check where available, automatic backup
of settings, read-back verification, recovery instructions, and a hard refusal
to flash while any device is in an unknown state.

## 7. Timing, retries and errors observed

- Legacy request: 3 s timeout, 5 retries, busy wait 100 ms, inter-request delay
  1 ms wired / 10 ms wireless (bundle `sy` request helper).
- SMP `sendSmpAndRetry`: up to 4 retries, 3 ms delay between polls, 3 s timeout;
  `sendAndGetFeatureData`: up to 5 retries, 100 ms busy delay, 3 s timeout.
- Global task queue serializes requests per device (`z0`/`B4` class); our core
  will do the same in the future transport worker.

## 8. Current implementation coverage

| Item | Location | Status |
| --- | --- | --- |
| Legacy read/write frames | `rapoo-core/src/protocol/legacy.rs` | ✅ tests |
| Feature reply parse (optional report ID) | same | ✅ tests |
| SMP envelope, CRC-16/XMODEM, chunking | `rapoo-core/src/protocol/smp.rs` | ✅ tests |
| CBOR encode/decode | `rapoo-core/src/protocol/cbor.rs` | ✅ tests |
| Hex helpers | `rapoo-core/src/protocol/mod.rs` | ✅ tests |
| Register map / reads / writes | — | 📄 future |
| Telink control, pairing, admin | — | 📄 future |
| SMP 8-byte command header, image upload | — | ⚠️ future |
| Firmware flashing | — | ❌ out of scope |
