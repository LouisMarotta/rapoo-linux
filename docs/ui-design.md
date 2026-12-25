# UI design

## Principles

The native shell is a **device settings app**, not a dashboard or landing page.

- Open straight to the connected device and its most-used setting (DPI).
- One navigation rail per device (DPI, Performance, Buttons, Lighting,
  Firmware, Device) and one task panel at a time.
- Plain flat surfaces, standard controls, normal type sizes; no hero copy,
  marketing taglines, gradients, glass panels, stats cards, galleries or
  decorative badges.
- No developer metadata in the UI: no driver names, VID/PID, manifest fields,
  protocol details, Rust/egui/CLI references or safety matrices.
- Keep the interface usable without images: cached official device pictures
  are shown when present, otherwise a simple icon placeholder.
- The top bar shows `Connected` when a real device is open, or a muted
  `Demo mode` label with a tooltip explaining why. Settings repeats the mode.
- Real-device edits stay in a draft: an **Unsaved changes** bar with Apply /
  Discard appears; Apply opens a confirmation dialog, saves a backup first and
  writes only after confirmation. Buttons and Lighting show "not available"
  for real devices until their codecs exist.

## Layout

```text
┌──────────────────────────────────────────────────────────────────────┐
│ [logo] Rapoo Linux   (Device) (Settings)          Demo mode  [theme] │
├──────────────────────────────────────────────────────────────────────┤
│  Device page: 24px margins                                           │
│  ┌───────────────┐  ┌──────────────────────────────────────────────┐ │
│  │ device image  │  │ DPI                                          │ │
│  │ VT9 MAX V2    │  │ Sensitivity stages for this profile.         │ │
│  │ 87% battery   │  │ ┌──────────────────────────────────────────┐ │ │
│  │ ───────────   │  │ │ Stages: [Stage 1 · 400] [Stage 2 · 800]  │ │ │
│  │ DPI           │  │ │ Sensitivity: Horizontal / Vertical       │ │ │
│  │ Performance   │  │ │ Presets: 400 800 1600 3200 6400 26000    │ │ │
│  │ Buttons       │  │ └──────────────────────────────────────────┘ │ │
│  │ Lighting      │  └──────────────────────────────────────────────┘ │
│  │ Firmware      │                                                   │
│  │ Device        │                                                   │
│  └───────────────┘                                                   │
└──────────────────────────────────────────────────────────────────────┘
```

### Pages

- **Device** (default):
  - Sidebar card: cached device photo, model name, battery percent and bar,
    navigation list with icons and selected-row highlight.
  - **DPI:** stage chips (select active), horizontal/vertical sensitivity
    sliders, preset chips.
  - **Performance:** polling-rate chips (125–8000 Hz), Motion Sync / Ripple
    control / Angle snapping switches, debounce and sleep sliders.
  - **Buttons:** device diagram + button list on the left; selected button's
    action choices on the right.
  - **Lighting:** effect chips, color swatches, brightness/speed sliders,
    preview strip.
  - **Firmware:** installed version, offline note, disabled check button.
  - **Device:** profile slots 1–5, name/battery/connection/firmware rows,
    disabled reset button.
- **Settings:** max-width 720 column with two cards:
  - **Appearance:** Light / Dark theme choice.
  - **About:** version, Demo mode, unofficial-project note.

## Design tokens (`crates/rapoo-app/src/theme.rs`)

Flat, high-contrast palette with one blue accent; no gradients or shadows.

| Token | Light | Dark |
| --- | --- | --- |
| Background | `#f4f5f7` | `#101113` |
| Card | `#ffffff` | `#181a1d` |
| Card border | `#e3e6eb` | `#2a2d33` |
| Text / muted / faint | `#14171c` / `#5f6b7a` / `#8a94a3` | `#f1f3f5` / `#9aa3af` / `#6b7280` |
| Accent / soft wash | `#2563eb` / `#eaf1ff` | `#4d8dff` / blue 14% |
| Good | `#12805c` | `#34c38f` |
| Track | `#eef0f3` | `#24272c` |
| Radii | cards 12 px, controls 8 px | same |

Typography: body 14, secondary 12–13, page title 20, section label 14.
Spacing: 8 px base, 16–24 px margins.

## Widgets and icons

`widgets.rs` provides flat `card`, `nav_tab`, `icon_button`, `choice_chip`,
`toggle_row`, custom `slider_row`, `info_row`, `sidebar_item`, `progress_bar`,
`device_picture`, `lighting_preview` and a small semantic `Icon` set (Mouse,
Sliders, Gear, Sun, Moon, Crosshair, Bolt, Key, Bulb, Chip).

Icons are a compile-time subset of
[Phosphor Icons](https://phosphoricons.com/) Regular via `egui-phosphor`
(`icons.rs`); only those ten glyphs are embedded. No hand-drawn icons, emoji or
image icon assets.

## Device imagery

Manifests declare `ui.assetsDir` and colour keys; the app loads
`thumb_<key>.png` (sidebar/cards) and `func_<key>.png` (Buttons diagram) from
the local cache (`~/.cache/rapoo-linux/assets`). The cache is filled only by the
explicit `rapoo assets fetch` CLI command; the GUI never downloads. Missing
images fall back to a simple icon placeholder.

## Interaction and accessibility

- Actions are collected during the frame and applied after painting; core
  validation stays in `rapoo-core`.
- Controls have labels and visible hover/selected states; hit targets are
  ≥ 32 px.
- Light/dark contrast is high; layout scrolls vertically and works at the
  900×620 minimum window size.

## Screenshots

- `docs/assets/device-dpi-light.png`
- `docs/assets/device-performance-light.png`
- `docs/assets/device-buttons-light.png`
- `docs/assets/device-lighting-light.png`
- `docs/assets/device-dpi-dark.png`
- `docs/assets/settings-light.png`

## Alternatives considered

| Option | Why not |
| --- | --- |
| Electron/Tauri web UI | Browser engine/JS bloat; contradicts native, debloated goal. |
| GTK4 | Native integration is good, but styling consistency and single-binary goals favor egui for now. |
| iced / Slint | Viable; more ceremony for the same result. |
| egui/eframe | Chosen: pure Rust, single binary, fast, headless screenshot support (ADR 0001). |
| Icon library | Phosphor via `egui-phosphor` (egui 0.38 compatible, compile-time subset). |
