use eframe::egui;

#[derive(Default)]
pub struct CapturaApp {
    selected_page: Page,
    is_recording: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Recorder,
    Magnifier,
    Library,
    Settings,
}

impl eframe::App for CapturaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("CAPTURA");
                ui.label("Capture everything. Keep it lightweight.");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("Early development build");
                });
            });
        });

        egui::SidePanel::left("navigation")
            .resizable(false)
            .default_width(170.0)
            .show(ctx, |ui| {
                ui.add_space(12.0);
                ui.heading("Workspace");
                ui.separator();
                for (page, label) in [
                    (Page::Recorder, "Recorder"),
                    (Page::Magnifier, "Screen magnifier"),
                    (Page::Library, "Recordings"),
                    (Page::Settings, "Settings"),
                ] {
                    if ui.selectable_label(self.selected_page == page, label).clicked() {
                        self.selected_page = page;
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label("Rust · MIT License");
                    ui.label(concat!("Version ", env!("CARGO_PKG_VERSION")));
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(16.0);
            match self.selected_page {
                Page::Recorder => self.recorder_page(ui),
                Page::Magnifier => {
                    ui.heading("Screen magnifier");
                    ui.label("Planned: circular and rectangular zoom, cursor tracking, freeze and spotlight.");
                    ui.colored_label(egui::Color32::YELLOW, "Magnifier engine is not implemented yet.");
                }
                Page::Library => {
                    ui.heading("Recordings");
                    ui.label("Your local recording library will appear here.");
                }
                Page::Settings => {
                    ui.heading("Settings");
                    ui.label("Capture, audio, quality, storage and shortcut settings will be added here.");
                }
            }
        });
    }
}

impl CapturaApp {
    fn recorder_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Screen recorder");
        ui.label("A lightweight recorder built with Rust.");
        ui.add_space(20.0);

        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(420.0);
            ui.vertical_centered(|ui| {
                ui.add_space(12.0);
                ui.heading("00:00:00");
                ui.label("Recording timer");
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!self.is_recording, egui::Button::new("Start recording")).clicked() {
                        self.is_recording = true;
                    }
                    if ui.add_enabled(self.is_recording, egui::Button::new("Stop")).clicked() {
                        self.is_recording = false;
                    }
                });
                ui.add_space(8.0);
            });
        });

        ui.add_space(16.0);
        ui.heading("Recording setup");
        egui::Grid::new("recording_setup").num_columns(2).show(ui, |ui| {
            ui.label("Capture source");
            ui.label("Not connected yet");
            ui.end_row();
            ui.label("Resolution");
            ui.label("To be configured");
            ui.end_row();
            ui.label("Frame rate");
            ui.label("30 FPS target");
            ui.end_row();
            ui.label("Output");
            ui.label("MP4 (planned)");
            ui.end_row();
        });
        ui.add_space(12.0);
        ui.colored_label(
            egui::Color32::LIGHT_BLUE,
            "This is the initial UI scaffold. Recording controls are placeholders; no screen is captured yet.",
        );
    }
}
