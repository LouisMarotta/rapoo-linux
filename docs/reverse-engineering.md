# Reverse engineering notes — AHUB 2.0 / hub.rapoo.com

This document records what was learned from the public web driver and how. It is
reference material for implementing a compatible, local-first Linux app. No
account was created, no private API was written to, and no HID device was opened
during this analysis.

## 1. Method and scope

1. Fetched the public HTML shell from `https://hub.rapoo.com/`.
2. Downloaded the JS/CSS module assets referenced by the HTML from
   `https://hwsoft.rapoo.com/webdriver/AHUB_WEB/dist/`.
3. Formatted the bundles with Prettier into a temporary directory and searched
   for transport, protocol, manifest, route and API code.
4. Loaded the public landing page in headless Chromium to capture the initial
   console logs, the network requests and a reference screenshot. WebHID
   `requestDevice` was never granted, so no device was touched.
5. Extracted manifest metadata with a throwaway Acorn AST script (kept out of
   this repository) and stored the result as
   [`crates/rapoo-core/data/catalog.json`](../crates/rapoo-core/data/catalog.json).
6. Cross-checked protocol observations against public prior art listed in
   [references/README.md](references/README.md).

Limitations: the bundle is minified, has no source maps, and contains multiple
device generations. Items marked *inferred* in [protocol.md](protocol.md) still
need offline fixture validation (and, in a later opt-in phase, hardware
confirmation by the user).

## 2. Snapshot

Captured 2026-12-24 from `https://hub.rapoo.com/`:

| Asset | Size | SHA-256 |
| --- | ---: | --- |
| `assets/js/index-Cb1PF5vF.js` | 3.2 MB | `9e6b1e57b413da21a7b473e54a1a01983747a23538feb58b3ddcf16b1a7834bc` |
| `assets/js/vendor-d5BRcTbO.js` | 663 KB | `e7c312cfe069ebcae6a40d3c32ab44d8427d3ab3444eab3564d44e85005dd387` |
| `assets/js/vue-vendor-BYUIAuol.js` | 77 KB | `75dbd6391a1ce0f5e32b0a0bf5ba7627e99fac889dae66c9511ace09d56fc10b` |
| `assets/js/three-Bwpx1Hya.js` | 482 KB | `b4b65d3700749f3dd11ef9f1316087fce0843288934ee6ba680b7aa65b6250bb` |
| `assets/css/index-BfiYhXjS.css` | 394 KB | `28182e323e2707bdea0ce7ac825e69324c5622d99910800b6dd12b5704063ae8` |

Base URL for assets: `https://hwsoft.rapoo.com/webdriver/AHUB_WEB/dist/`.
The HTML declares a restrictive CSP for `hub.rapoo.com` and loads a cnzz
analytics script; neither is reproduced by this project.

## 3. Application shape

- Vue 3 single-page app (`vue-vendor-*.js`), `vue-router` history routing,
  custom reactive stores (no Pinia `defineStore`), `three.js` for some visual
  effects, and vendored libraries including `cbor-x` (CBOR), JSZip, and an
  axios-like HTTP wrapper.
- There are two execution modes:
  - **Browser**: WebHID (`navigator.hid`) is the transport; devices are selected
    via a user-gesture permission prompt.
  - **Electron desktop shell** (`window.electronAPI` present, 70 references):
    the shell adds tray/notice windows, store get/set, device sync, game lists,
    auto-update, logging, and a `node-hid` fallback (`Rl` class). Routes `/tray`
    and `/notice` exist for those windows.
- The main bundle statically embeds device manifests and registers drivers.
  On load it logs:

  ```text
  [DeviceFactory] Registered driver: VT_nrf54L
  [DeviceFactory] Registered driver: VT_CH584
  [DeviceFactory] Registered driver: CH585M
  [DeviceFactory] Registered driver: GCOME_AP
  [DeviceFactory] Registered driver: OHID        (registered twice)
  [DeviceFactory] Registered driver: Telink_Base
  [DeviceFactory] Registered driver: VT_nrf54L_Base
  [DeviceFactory] Registered driver: TelinkKeyboard
  [DeviceFactory] Registered driver: CH315
  [DeviceFactory] Registered driver: LM20RT
  [DeviceFactory] Registered driver: Telink3228C_Mouse
  [DeviceFactory] Registered driver: Telink8273_Mouse
  [DeviceFactory] Registered driver: Telink8373_Mouse
  [manifests] loaded 98/115
  ```

## 4. WebHID, not WebUSB

The site is often described as a "WebUSB" driver, but the analysed bundle uses
**WebHID**:

- `navigator.usb` occurrences: **0**.
- `navigator.hid.requestDevice({ filters: [{ usagePage: 65280 }] })` and
  `navigator.hid.getDevices()` are used to find devices (`usagePage 0xFF00`,
  vendor-defined).
- Data moves through `HIDDevice.sendReport` (output reports),
  `sendFeatureReport` / `receiveFeatureReport` (feature reports) and
  `inputreport` events.
- The string "WebUSB" appears only in UI help text about USB 2.0/3.0 and 16K
  polling, plus a `bcdUSB` verification helper; no WebUSB device API is called.
- A `NodeHID` transport class is used when `window.require('node-hid')` is
  available (Electron). It prefixes the report ID into a byte array for
  `node-hid`.

**Linux implication:** the native equivalent of WebHID is the kernel `hidraw`
interface (`/dev/hidraw*`, `HIDIOCGFEATURE`/`HIDIOCSFEATURE`/`HIDIOCGINPUT` and
`write`/`read`). The report IDs and payloads are the same as in WebHID, except
Linux hidraw buffers usually include the report ID byte while WebHID passes it
separately. Our protocol parsers accept both forms.

## 5. Device manifests

- 115 lazy module entries are registered in the manifest map; at runtime the
  global build keeps 98 (`[manifests] loaded 98/115`).
- Static AST extraction recovered **108 manifest objects**, of which **86** are
  flagged global. Several manifests are region-only (`china_cybercafe`,
  `china_game`, `china_office`); one manifest contains the vendor typo
  `"globle"` instead of `"global"`.
- Global breakdown in `catalog.json`: 76 mice, 5 keyboards, 4 bases, 1 dongle.
- Drivers in the global set: `VT_nrf54L` (72), `TelinkKeyboard` (4), `LM20RT`
  (3), `Telink_Base` (2), `VT_nrf54L_Base` (2), `VT_CH584` (2), `GCOME_AP` (1).

Manifest fields (sample: `VT9 MAX V2`):

```jsonc
{
  "model": "VT9 MAX V2",
  "mainControl": "VT9 MAX V2",
  "dongleModel": "Dongle_NordicLM20",
  "type": "mouse",
  "hardware": {
    "vendorId": 9390,                  // 0x24ae
    "productId": [19208, 6920],        // wired 0x4b08, receiver 0x1b08
    "currentPid": 19208,
    "transport": "HID",
    "filters": [
      { "usagePage": 65280, "usage": 2,  "type": "default" },
      { "usagePage": 65280, "usage": 14, "type": "update" },
      { "usagePage": 65280, "usage": 1,  "type": "updateWCH" }
    ]
  },
  "driver": "VT_nrf54L",
  "ui": {
    "assetsDir": "manifests/VT9 MAX V2",
    "icon": "Hardware-Wireframe-Mouse",
    "colors": {
      "series": [
        { "name": "common.products.VT9_MAX_V2.Black", "value": "#2B2B2B", "key": "Black" },
        { "name": "common.products.VT9_MAX_V2.White", "value": "#F8FAFF", "key": "White" }
      ],
      "current": "Black"
    }
  },
  "capabilities": [
    { "type": "dpi", "config": { ... } },
    { "type": "lighting", "config": { "effects": [...] } },
    { "type": "mouseKeys", ... },
    { "type": "mousePerf", ... },
    { "type": "config", "config": { "configSlots": [...] } },
    { "type": "firmware", ... }
  ],
  "layout": { "keys": [ ... ], "image": "frame", "unit": 40 }
}
```

Capability types observed across manifests include: `dpi`, `config`, `lighting`,
`mouseKeys`, `keyboardKeys`/`keys`, `keyFeatures`, `macro`, `mousePerf`,
`keyboardPerf`, `parameters`, `itinerary`, `crossDevice`, `baseScreen`,
`baseChildDevice`, `pairing`, `firmware`, `factoryReset`, `input-report`, and
update-related capabilities (`updateWCH`, `updateReceiver`, `update`). The UI
uses these capabilities to show or hide tabs, and `layout.keys` to draw the
keyboard/mouse maps.

Our `catalog.json` keeps compatibility metadata (model, kind, driver, main
control, dongle model, VID/PIDs, transport, regions, global flag, HID filters,
`assets_dir`, colour keys, icon/layout hints). Full layouts and vendor artwork
are not copied into the repository.

### Device image assets

The bundle resolves images from the manifest's `ui.assetsDir` and colour keys
through `I1(...)` → `https://hwsoft.rapoo.com/webdriver/AHUB_WEB/dist/<path>`:

| UI usage | Relative path |
| --- | --- |
| Home / device card thumbnail | `<assetsDir>/thumb_<colorKey>.png` |
| Mouse device view | `<assetsDir>/func_<colorKey>.png` |
| Keyboard device frame | `<assetsDir>/frame-light.png` / `frame-dark.png` |
| Dock / base preview | `<assetsDir>/func_base.png`, `func_light.png`, `func_logo.png` |
| Report-rate artwork | `<assetsDir>/rt_<key>.png`, `rt_left.svg`, `rt_right.svg` |
| Function key art | `<assetsDir>/func_<key>.png`, `<assetsDir>/<url>.svg` |

Example: `manifests/VT9 MAX V2/thumb_Black.png` (688×494 RGBA) and
`func_Black.png` (634×400 RGBA). Our app caches these locally via the optional
`rapoo assets fetch` command (feature `assets-fetch`); the default build and
GUI never download anything and fall back to vector artwork when the cache is
empty.

## 6. Routes and screens

The Vue router defines:

- `/` → Home (device cards / connect prompt, ads, background wallpaper)
- `/device` → type-specific child routes:
  - Keyboard: `light`, `keys`, `performance-settings`, `settings`, `itinerary`
  - Mouse: `dpi`, `light`, `keys`, `rt` (report-rate/16K), `performance`,
    `parameters`, `cross-device`, `settings`
  - Base/dock: `pages`, `player`, `light`, `settings`
- `/login`, `/headerConsole`
- `/tray`, `/notice` (Electron auxiliary windows)
- 404 catch-all

Global dialogs/screens visible in strings: settings (language, theme,
wallpaper, startup, update, logs, about), macro editor, profile/config manager,
game & application profiles, device color, pairing guides, firmware update
stages and bootloader/updater device picker, 16K USB-speed help.

The landing page reference screenshot shows the visual language: light
glassmorphism, soft gradient background, rounded pills for `Home` /
`My Configuration`, top-right account and settings icons, and a central glass
card with a single black "Connect Devices" button.

## 7. Network services (deliberately not implemented)

From the CSP and code:

| Prefix / host | Purpose | Our stance |
| --- | --- | --- |
| `https://auth.rapoo.cn` (`/apiAuth/...`) | Account login, register, password reset, WeChat binding | Omitted. No account required. |
| `https://driverapi.rapoo.cn` (`/apiDriver/...`) | Home product list / ads, driver APIs | Omitted. |
| `https://driverapitest.rapoo.cn` (`/apiAds/...`) | Ads test endpoint | Omitted. |
| `https://*.cnzz.com` | Analytics script | Omitted. |
| `https://hwsoft.rapoo.com/RapooDriver/Firmware` (global) / `https://soft.rapoo.com/RapooDriver/Firmware` (CN) | Firmware `version.json` + packages | Referenced in docs only; no fetching in milestone 0. |
| `https://hid.rapoo.cn`, `https://hwsoft.rapoo.com/webdriver` | Assets, firmware, update files | Not loaded at runtime. |

Firmware packages are fetched per `mainControl` directory with a `version.json`
containing a `Device[0]` record (fields such as `FirmwareVersion`,
`FirmwareURL`, `TransparentVersion`, `ScreenVersion`). Packages may be ZIPs that
must contain exactly one `.bin`. This is documented for a future opt-in phase;
the current build never downloads or flashes anything.

## 8. Prior art and validation

Public reverse-engineering projects independently confirm the transport used by
several Rapoo generations:

- `OpenMouse-Project/mouse-protocol`: `docs/rapoo-vt2.md` and
  `docs/rapoo-vt9-pro-testing.md` document output report `0x06` / feature `0x08`,
  status `0x01` OK / `0x02` busy, command bytes `0xa4` read / `0xa5` write /
  `0xaa` battery, register addresses (`0x0880` polling, `0x0888`/`0x08c8` DPI,
  `0x0898` active stage, `0x08c0` debounce, `0x08c2` sleep, `0x08c3` flags,
  `0x08c4` angle, profile stride `0x400`) and battery in input report `0x07`.
- `pedro3z0/rapoo-software-linux` provides a Linux CLI/TUI, udev rule, backup /
  restore flow and protocol documentation based on the Windows "A HUB" driver
  and `hub.rapoo.cn`.

These agree with the bundle's constants: report `6` / feature `8`, busy `2` /
ok `1`, read `[164]`, write `[165]`, and status-byte polling. Where the JS uses
dynamic address maps, the exact numeric addresses above are taken from the prior
art and must be treated as *measured on specific models*, not universal.

## 9. Open questions

- Exact command framing for every driver generation (the bundle has several:
  `VT_nrf54L`, `CH585M`, `VT_CH584`, `GCOME_AP`, `OHID`, `TelinkKeyboard`,
  `Telink3228C/8273/8373`, `LM20RT`, `CH315`). Our codecs cover the common
  legacy and SMP paths; the rest are documented at a high level.
- Full meaning of SMP header bytes (`[0x0A, 0, len_lo, len_hi, 0, 1, seq, 1]`)
  and the `enterUpdateMode` exchange (`sendAndGetFeatureData(6, [ff a8 01])`).
- Which feature report offset carries the SMP acknowledgement (bundle reads
  byte 3 of feature report `9` in one path).
- Macro payload compression/encoding and per-model key action tables.
- 16K polling / USB3 detection (`GetInfo` offset 6 bits) and its WCH driver.
