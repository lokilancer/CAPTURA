#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod capture;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("CAPTURA")
            .with_inner_size([980.0, 640.0])
            .with_min_inner_size([720.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "CAPTURA",
        options,
        Box::new(|_creation_context| Ok(Box::new(app::CapturaApp::default()))),
    )
}
