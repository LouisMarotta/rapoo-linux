//! Native desktop shell entry point.

mod app;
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
    --theme <light|dark>     Start with a specific appearance
    --page <home|device|settings>
    --tab <overview|dpi|performance|buttons|lighting|firmware|settings>
    --accent <0-5>           Accent index (violet, blue, teal, lime, amber, rose)
    --width <px>             Initial window width (default 1240)
    --height <px>            Initial window height (default 800)
    -h, --help               Print this help
    -V, --version            Print version

SAFETY:
    This build only renders an in-memory demo device. It never opens
    /dev/hidraw, never sends USB/HID reports and makes no network requests.
";

fn main() -> ExitCode {
    let mut startup = Startup::default();
    let mut window_width = 1240.0_f32;
    let mut window_height = 800.0_f32;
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
            "--theme" => match args.next().as_deref() {
                Some("light") => startup.theme = Some(ThemeMode::Light),
                Some("dark") => startup.theme = Some(ThemeMode::Dark),
                other => {
                    eprintln!("error: --theme expects light or dark, got {other:?}");
                    return ExitCode::from(2);
                }
            },
            "--page" => match args.next().as_deref() {
                Some("home") => startup.page = Some(Page::Home),
                Some("device") => startup.page = Some(Page::Device),
                Some("settings") => startup.page = Some(Page::Settings),
                other => {
                    eprintln!("error: --page expects home, device or settings, got {other:?}");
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
            "--accent" => match args.next().as_deref().and_then(|v| v.parse::<usize>().ok()) {
                Some(index) if index < theme::ACCENTS.len() => startup.accent = Some(index),
                _ => {
                    eprintln!(
                        "error: --accent expects an index 0..={}",
                        theme::ACCENTS.len() - 1
                    );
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
            .with_min_inner_size([1000.0, 660.0]),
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
