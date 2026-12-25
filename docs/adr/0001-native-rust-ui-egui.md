# ADR 0001 — Native Rust UI with egui/eframe

- Status: accepted
- Date: 2026-12-24

## Context

The official AHUB 2.0 experience is a Vue web app (with an Electron wrapper).
We want a Linux-native, debloated, fast and secure desktop app with a shared
Rust core for CLI commands. Options considered: Electron/Tauri (web UI), GTK4
(gtk-rs/relm4), Slint, iced, egui/eframe.

## Decision

Build the desktop shell in Rust with **egui/eframe** using the `glow` renderer,
X11 + Wayland support, default fonts, and hand-painted widgets/icons. No
webview, JS, image assets or icon fonts.

## Consequences

- Single native binary, fast startup, tiny runtime footprint, no browser
  engine or Node toolchain.
- Custom glass/vector visual language is straightforward and testable headless
  (`--features screenshot` under Xvfb).
- We forgo native GTK widgets/theming and screen-reader support for now;
  AccessKit/keyboard activation are tracked in the roadmap.
- `eframe` still brings a sizeable Rust dependency tree (winit, glutin, glow);
  acceptable versus a browser engine, and release profile strips/LTOs it.

## Alternatives

- Tauri/Electron: rejected (webview/JS bloat, security surface, not "native").
- GTK4: rejected for styling flexibility and extra system stack for this
  cross-distro single-binary goal; revisit if deep desktop integration wins.
- Slint/iced: viable but less direct for custom painted visuals and headless
  screenshot iteration.
