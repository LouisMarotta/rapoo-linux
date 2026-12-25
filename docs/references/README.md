# References

## Official software analysed

- AHUB 2.0 web driver: <https://hub.rapoo.com/>
- Assets: `https://hwsoft.rapoo.com/webdriver/AHUB_WEB/dist/`
- Key bundle: `assets/js/index-Cb1PF5vF.js`
  (SHA-256 `9e6b1e57b413da21a7b473e54a1a01983747a23538feb58b3ddcf16b1a7834bc`)
- Other bundles/CSS hashes are listed in
  [reverse-engineering.md](reverse-engineering.md#2-snapshot).

## Prior art (protocol validation)

- OpenMouse-Project/mouse-protocol — Rapoo VT2:
  <https://github.com/OpenMouse-Project/mouse-protocol/blob/main/docs/rapoo-vt2.md>
- OpenMouse-Project/mouse-protocol — Rapoo VT9 Pro testing:
  <https://github.com/OpenMouse-Project/mouse-protocol/blob/main/docs/rapoo-vt9-pro-testing.md>
- OpenMouse-Project/mouse-protocol — Rapoo HID driver source:
  <https://github.com/OpenMouse-Project/mouse-protocol/blob/main/src/drivers/rapoo/hid.ts>
- pedro3z0/rapoo-software-linux — Linux CLI/TUI, udev rules, backups:
  <https://github.com/pedro3z0/rapoo-software-linux>
- Emlynix/whisker — Rapoo support PR:
  <https://github.com/Emlynix/whisker/pull/7>

## OEM UI survey

- Logitech G HUB basics:
  <https://www.logitechg.com/en-us/software/guides/g-hub-basics>
- Logitech G HUB getting started:
  <https://support.logi.com/hc/en-us/articles/26234770570775-Getting-Started-Logitech-G-HUB>
- Corsair iCUE keyboard setup:
  <https://help.corsair.com/hc/en-us/articles/360058862252-How-to-Set-up-Corsair-gaming-keyboards-in-iCUE-4-and-newer>
- Keychron Launcher guide:
  <https://www.keychron.com/blogs/news/keychron-launcher-guide>
- VIA usage guide:
  <https://docs.keeb.io/via>
- PC Watch comparison of Logitech/Razer/etc. utilities:
  <https://pc.watch.impress.co.jp/docs/topic/feature/1407117.html>

## Agentic development and Rust guidance

- AGENTS.md conventions: <https://agents.md/>
- rust-lang/rust AGENTS.md:
  <https://github.com/rust-lang/rust/blob/main/AGENTS.md>
- Microsoft Pragmatic Rust Guidelines:
  <https://microsoft.github.io/rust-guidelines/>
- Rust API guidelines: <https://rust-lang.github.io/api-guidelines/>
- Rust project AGENTS.md guide:
  <https://setupkit.app/guides/agents-md-rust>

## UPower / desktop battery integration

- UPower Device D-Bus API: <https://upower.freedesktop.org/docs/Device.html>
- GNOME help — check battery status (Power → Devices):
  <https://help.gnome.org/gnome-help/power-status.html>
- KDE bug showing a UPower mouse battery in the Power & Battery widget:
  <https://bugs.kde.org/show_bug.cgi?id=517685>
- Reference userspace `/dev/uhid` battery bridge:
  <https://github.com/arkady-emelyanov/basilisk-battery>
- GNOME extension reading UPower peripherals:
  <https://github.com/vchlum/wireless-hid>

## Linux HID / GUI

- Linux kernel hidraw documentation:
  <https://docs.kernel.org/hid/hidraw.html>
- hidapi: <https://github.com/libusb/hidapi>
- egui: <https://docs.rs/egui> / <https://docs.rs/eframe>
- Phosphor Icons: <https://phosphoricons.com/> (MIT)
- egui-phosphor: <https://github.com/amPerl/egui-phosphor> / <https://docs.rs/egui-phosphor>
- Rust desktop comparison (UI/RSS notes):
  <https://github.com/HeyVasily/rust-desktop-comparison>
- Choosing a Rust GUI stack for Linux:
  <https://danielcosenza.com/posts/lx-rust-linux-desktop-gui-frameworks>
