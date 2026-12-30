#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod theme;
mod ui;
mod widgets;

use app::SettingsApp;
use eframe::egui;
use haytool_scrcpy_core::config::{exe_base_dir, AppConfig};

fn main() -> eframe::Result<()> {
    let base_dir = exe_base_dir();
    let cfg = AppConfig::load_or_create(&base_dir).unwrap_or_default();
    let w = cfg.window_width.unwrap_or(1280.0).max(1160.0);
    let h = cfg.window_height.unwrap_or(760.0).max(700.0);

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([w, h])
        .with_min_inner_size([1160.0, 700.0])
        .with_title("Scrcpy HaYTooL Ayarları");

    // Extract embedded 64x64 PNG payload from icons/settings.ico (offset 22) for crisp taskbar & Task Manager icon.
    let ico_bytes = include_bytes!("../../../../icons/settings.ico");
    if ico_bytes.len() > 22 && &ico_bytes[22..30] == b"\x89PNG\r\n\x1a\n" {
        if let Ok(icon) = eframe::icon_data::from_png_bytes(&ico_bytes[22..]) {
            viewport = viewport.with_icon(icon);
        }
    }

    if let (Some(x), Some(y)) = (cfg.window_x, cfg.window_y) {
        if x > -2000.0 && y > -2000.0 && x < 10000.0 && y < 10000.0 {
            viewport = viewport.with_position([x, y]);
        }
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Scrcpy HaYTooL Ayarları",
        options,
        Box::new(|cc| Ok(Box::new(SettingsApp::new(cc)))),
    )
}
