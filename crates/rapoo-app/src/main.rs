//! Native desktop shell entry point.

mod app;
mod battery;
mod icons;
mod textures;
mod theme;
mod views;
mod widgets;

use std::process::ExitCode;

use eframe::egui;
use theme::ThemeMode;

use crate::app::{DeviceTab, Page, RapooApp, Startup};

const HELP: &str = "\
rapoo-hub — native Rapoo device hub (mock backend, no hardware access)

USAGE:
    rapoo-hub [OPTIONS]

OPTIONS:
    --demo                   Force the in-memory demo device (no hardware access)
    --theme <light|dark>     Start with a specific appearance
    --page <device|settings>
    --tab <dpi|performance|buttons|lighting|firmware|device>
    --width <px>             Initial window width (default 1100)
    --height <px>            Initial window height (default 760)
    -h, --help               Print this help
    -V, --version            Print version

SAFETY:
    By default the app opens the first supported Rapoo device read-only.
    Settings are written only after you press Apply and confirm; a backup is
    saved first. Use --demo to force the in-memory demo device and avoid all
    hardware access.
";

fn main() -> ExitCode {
    let mut startup = Startup::default();
    if std::env::var("RAPOO_BACKEND")
        .map(|value| value.eq_ignore_ascii_case("mock"))
        .unwrap_or(false)
    {
        startup.demo = true;
    }
    let mut window_width = 1100.0_f32;
    let mut window_height = 760.0_f32;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("rapoo-hub {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--demo" => startup.demo = true,
            "--theme" => match args.next().as_deref() {
                Some("light") => startup.theme = Some(ThemeMode::Light),
                Some("dark") => startup.theme = Some(ThemeMode::Dark),
                other => {
                    eprintln!("error: --theme expects light or dark, got {other:?}");
                    return ExitCode::from(2);
                }
            },
            "--page" => match args.next().as_deref() {
                Some("device") => startup.page = Some(Page::Device),
                Some("settings") => startup.page = Some(Page::Settings),
                other => {
                    eprintln!("error: --page expects device or settings, got {other:?}");
                    return ExitCode::from(2);
                }
            },
            "--tab" => match args.next().as_deref().and_then(DeviceTab::parse) {
                Some(tab) => startup.tab = Some(tab),
                None => {
                    eprintln!("error: unknown --tab value");
                    return ExitCode::from(2);
                }
            },
            "--width" => match args.next().as_deref().and_then(|v| v.parse::<f32>().ok()) {
                Some(value) if (800.0..=3840.0).contains(&value) => window_width = value,
                _ => {
                    eprintln!("error: --width expects 800..=3840");
                    return ExitCode::from(2);
                }
            },
            "--height" => match args.next().as_deref().and_then(|v| v.parse::<f32>().ok()) {
                Some(value) if (600.0..=2160.0).contains(&value) => window_height = value,
                _ => {
                    eprintln!("error: --height expects 600..=2160");
                    return ExitCode::from(2);
                }
            },
            other => {
                eprintln!("error: unknown argument {other:?}\nTry --help.");
                return ExitCode::from(2);
            }
        }
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Rapoo Linux — Native Hub")
            .with_app_id("rapoo-linux")
            .with_inner_size([window_width, window_height])
            .with_min_inner_size([900.0, 620.0]),
        ..Default::default()
    };

    match eframe::run_native(
        "Rapoo Linux",
        options,
        Box::new(move |cc| Ok(Box::new(RapooApp::new(cc, startup)))),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: could not start the native shell: {error}");
            ExitCode::FAILURE
        }
    }
}
