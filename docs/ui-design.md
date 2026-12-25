# UI design

## 1. What OEM configuration apps do

Surveyed patterns (links in [references/README.md](references/README.md)):

- **Logitech G HUB:** home page shows connected devices as the central object;
  clicking a device opens feature tabs; global settings live behind a top-left
  menu; profiles/apps are a separate layer.
- **Razer Synapse / Corsair iCUE:** per-device dashboard with a persistent
  sidebar of feature modules (customize, performance, lighting, assignments),
  profile slots, and explicit save/apply for many changes.
- **VIA / Vial (web configurators):** top tab strip for Keymap / Macros /
  Lighting / Save+Load; direct editing with a clear "connected" state.
- **Keychron Launcher:** browser-based, device-first, tabs for remap / macros /
  lighting / firmware, strong "Connect" call to action.
- **Rapoo AHUB 2.0:** light glassmorphism; top-left `Home` and
  `My Configuration` pills; top-right account and settings; central connect
  card; per-device pages for lighting/keys/performance/DPI/firmware; profile
  slots and pairing/firmware dialogs; tray window in the Electron build.

Common structure we adopt:

1. **Device-first home** with one prominent card per connected device and
   battery/connection status.
2. **Per-device sidebar** grouping tasks (DPI, performance, buttons, lighting,
   firmware, settings) rather than a deep menu tree.
3. **Immediate visual feedback** with clear "mock/read-only" status; dangerous
   actions (firmware, reset, pairing) separated and confirmed.
4. **Profile slots** surfaced near the device identity.
5. **Global preferences** (appearance, safety, about) kept out of device pages.

## 2. Native shell

Implemented with egui/eframe (glow) — a single native binary, no webview, no
JS, no external assets. Visual language: light glass by default with an airy
layered background; dark glass alternative; rounded 24 px cards, translucent
fills, soft shadows, pill navigation, vector icons and a stylized vector mouse
illustration.

### Layout

```text
┌──────────────────────────────────────────────────────────────────────┐
│ [logo] Rapoo Linux   (Home) (Device) (Settings)   [DEMO·HW OFF][☾][⚙]│
├──────────────────────────────────────────────────────────────────────┤
│  Page content (scrollable, 28 px horizontal margins)                 │
└──────────────────────────────────────────────────────────────────────┘
```

- **Home:** hero text → device hero card (cached official device image or
  vector fallback, chips, battery ring, DPI/polling stats, actions) + safety
  card (hardware off, checks, read-only rail) → 4 catalog stat cards → device
  gallery with cached thumbnails of featured models → supported families +
  "Try the shared core" CLI commands → disclaimer footer.
- **Device:** header with model/IDs and `CONNECTED` + `MOCK SNAPSHOT` badges;
  left sidebar card (mini device, battery, section nav, "Demo data only");
  main content card per tab:
  - Overview: 4 metric cards, connection + firmware cards, safety note.
  - DPI & Sensor: stage chips, X/Y sliders (100–26000 CPI), quick presets.
  - Performance: polling chips (125–8000 Hz), motion sync / ripple / angle
    toggles, debounce and sleep sliders.
  - Buttons: button list with selected row, action chips (12 vendor-style
    actions), safety note.
  - Lighting: effect chips, colour swatches, brightness/speed sliders, live
    preview bar.
  - Firmware: version, offline badge, mechanism, warning card, disabled
    actions.
  - Device settings: profile slots 1–5, identity rows, factory reset disabled.
- **Settings:** appearance (light/dark tiles, 6 accent swatches), safety &
  privacy rows, shared-core paths, about/license/disclaimer.

### Tokens (`crates/rapoo-app/src/theme.rs`)

| Token | Light | Dark |
| --- | --- | --- |
| Background | `#f2f3f8` + soft blue/pink/mint glows | `#0b0e14` + violet/teal/magenta glows |
| Panel | white @ 77% alpha | `#161b26` @ 82% |
| Panel stroke | white @ 90% | white @ 8% |
| Text / muted / faint | `#10131a` / `#5b6474` / `#8a93a3` | `#f2f5fa` / `#9aa5b8` / `#6b768a` |
| Accent | 6 choices, default violet `#7c5cff` | same |
| Good / warn | `#0e9f6e` / `#b45309` | `#34d399` / `#fbbf24` |
| Radii | cards 24, pills 19, inputs 12 | same |

Typography: system default egui fonts; body 14, small 11.5–12.5, headings
26–34, monospace 12–13. Spacing: 10 px base, 14–18 px card gaps, 20–24 px card
padding.

### Widgets and icons

`widgets.rs` provides `card`, `badge`, `nav_pill`, `icon_button`,
`primary_button`, `ghost_button`, `choice_chip`, `metric_card`, `battery_ring`,
`mouse_art`, `device_picture` (cached texture or vector fallback), `toggle_row`,
`slider_row` (custom slider), `info_row`, `sidebar_item`, `lighting_preview`,
`progress_bar`, and a semantic `Icon` set (Home, Mouse, Gear, Shield, Sun, Moon,
Battery, Bolt, Palette, Sliders, Keyboard, Lock, Info, Check, ChevronRight,
Sparkle, Warning, Layers, Crosshair, Key, Bulb, Chip, Grid, Reset, Terminal).

Icons are rendered from a compile-time subset of
[Phosphor Icons](https://phosphoricons.com/) Regular via the `egui-phosphor`
crate: `icons.rs` lists the ~25 glyphs used by the app and the `subset!` macro
embeds only those into a tiny TTF registered as a proportional-text fallback.
No hand-drawn icons, emoji or image icon assets are used.

### Device imagery

The official manifests name images via `ui.assetsDir` + colour key
(`thumb_<key>.png`, `func_<key>.png`, `frame-light/dark.png`). The app reads
them from `~/.cache/rapoo-linux/assets` (populated only by the explicit
`rapoo assets fetch` CLI command) and shows them in the home hero, device
sidebar, Buttons tab and home gallery. When the cache is empty it falls back to
the vector mouse illustration, so the UI still works offline out of the box.

### Safety labeling

Every screen keeps the top-bar `DEMO · HARDWARE OFF` badge; Home has a full
safety card; Device shows `MOCK SNAPSHOT`; controls update only in-memory
state and notes say so; firmware actions are visibly disabled.

## 3. Interaction model

- Navigation: top bar pills or sidebar items; actions are collected during the
  frame and applied after painting (validated by `rapoo-core`).
- Controls are live against the demo snapshot (no persistence yet). Values are
  validated: DPI 100–26000, polling in {125,250,500,1000,2000,4000,8000},
  debounce 0–32 ms, sleep 1–60 min, brightness/speed 0–100, profiles 0–4,
  `#rrggbb` colours.
- Hover states on all clickable elements; pointer cursor; tooltips on icon
  buttons and colour swatches.
- CLI parity: every mock action has a `rapoo ...` equivalent; `rapoo shell`
  offers the same in a REPL.

## 4. Accessibility and responsiveness

- Text contrast meets AA for primary/muted text on panels in both themes.
- Controls have text labels or tooltips; hit targets are ≥ 32 px (most 38–42).
- Layout is fluid: two-column rows use fractions of available width with
  fixed minimum widths; content scrolls vertically. Verified at 1240×800; the minimum 1000×660
  window is configured but should be re-checked when new rows are added.
- Keyboard navigation relies on egui focus for built-in widgets; custom
  painted widgets currently support pointer interaction only. Adding
  `Sense::focusable`/keyboard activation and AccessKit is on the roadmap.

## 5. Reference screenshots

- `docs/assets/home-light.png`
- `docs/assets/device-overview-light.png`
- `docs/assets/device-buttons-light.png`
- `docs/assets/device-lighting-dark.png`

## 6. Alternatives considered

| Option | Why not (for this project) |
| --- | --- |
| Electron/Tauri + web UI | Reintroduces a browser engine/JS stack; larger memory/binary; contradicts debloated native goal. |
| GTK4 (gtk-rs/relm4) | Great native integration but ties look to system themes and requires GTK dev/runtime stack; custom glass styling is more work. |
| Slint | Nice declarative UI, but extra language/tooling and license considerations; heavier integration for our custom vector visuals. |
| iced | Pure Rust retained/Elm UI; good fit but more ceremony for the same result; egui gives faster iteration and easy headless screenshots. |
| egui/eframe | Chosen: pure Rust, tiny API, custom painting, single binary, fast startup, no webview, headless screenshot support. See ADR 0001. |
| Icon library | **Phosphor** via `egui-phosphor` (MIT/Apache-2.0, egui 0.38 compatible, compile-time subset). Alternatives considered: Lucide (no first-class egui crate for 0.38), Tabler/Remix via `shadcn-egui-icons-*` (heavier integration), Material icons (dated look), hand-drawn vectors (rejected: inconsistent). |
