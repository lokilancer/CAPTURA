use eframe::egui;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    time::{Duration, Instant},
};

use crate::capture::{self, CaptureEvent};

pub struct CapturaApp {
    selected_page: Page,
    status: RecorderStatus,
    output_path: Option<PathBuf>,
    stop_flag: Option<Arc<AtomicBool>>,
    pause_flag: Option<Arc<AtomicBool>>,
    event_tx: Sender<CaptureEvent>,
    event_rx: Receiver<CaptureEvent>,
    segment_started: Option<Instant>,
    elapsed_before_pause: Duration,
    last_error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Recorder,
    Magnifier,
    Library,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum RecorderStatus {
    #[default]
    Idle,
    Starting,
    Recording,
    Paused,
    Stopping,
    Failed,
}

impl Default for CapturaApp {
    fn default() -> Self {
        let (event_tx, event_rx) = mpsc::channel();
        Self {
            selected_page: Page::Recorder,
            status: RecorderStatus::Idle,
            output_path: None,
            stop_flag: None,
            pause_flag: None,
            event_tx,
            event_rx,
            segment_started: None,
            elapsed_before_pause: Duration::ZERO,
            last_error: None,
        }
    }
}

impl eframe::App for CapturaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_capture_events();
        if matches!(
            self.status,
            RecorderStatus::Recording | RecorderStatus::Paused | RecorderStatus::Stopping
        ) {
            ctx.request_repaint_after(Duration::from_millis(200));
        }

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
                    if ui
                        .selectable_label(self.selected_page == page, label)
                        .clicked()
                    {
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
                    ui.label(
                        "Planned: circular and rectangular zoom, cursor tracking, freeze and spotlight.",
                    );
                    ui.colored_label(
                        egui::Color32::YELLOW,
                        "Magnifier engine is not implemented yet.",
                    );
                }
                Page::Library => {
                    ui.heading("Recordings");
                    ui.label("Your local recording library will appear here.");
                    if let Some(path) = &self.output_path {
                        ui.label(format!("Latest output: {}", path.display()));
                    }
                }
                Page::Settings => {
                    ui.heading("Settings");
                    ui.label(
                        "Capture, audio, quality, storage and shortcut settings will be added here.",
                    );
                }
            }
        });
    }
}

impl CapturaApp {
    fn process_capture_events(&mut self) {
        while let Ok(event) = self.event_rx.try_recv() {
            match event {
                CaptureEvent::Started(path) => {
                    self.output_path = Some(path);
                    self.status = RecorderStatus::Recording;
                    self.segment_started = Some(Instant::now());
                    self.elapsed_before_pause = Duration::ZERO;
                }
                CaptureEvent::Stopped(path) => {
                    self.output_path = Some(path);
                    self.status = RecorderStatus::Idle;
                    self.stop_flag = None;
                    self.pause_flag = None;
                    self.segment_started = None;
                }
                CaptureEvent::Failed(message) => {
                    self.status = RecorderStatus::Failed;
                    self.stop_flag = None;
                    self.pause_flag = None;
                    self.segment_started = None;
                    self.last_error = Some(message);
                }
            }
        }
    }

    fn start_recording(&mut self) {
        let path = capture::default_output_path();
        let stop_flag = Arc::new(AtomicBool::new(false));
        let pause_flag = Arc::new(AtomicBool::new(false));
        let stop_for_worker = Arc::clone(&stop_flag);
        let pause_for_worker = Arc::clone(&pause_flag);
        let events = self.event_tx.clone();
        let worker_path = path.clone();

        self.status = RecorderStatus::Starting;
        self.output_path = Some(path);
        self.stop_flag = Some(stop_flag);
        self.pause_flag = Some(pause_flag);
        self.last_error = None;

        std::thread::spawn(move || {
            if let Err(error) = capture::start_recording(
                worker_path,
                stop_for_worker,
                pause_for_worker,
                events.clone(),
            ) {
                let _ = events.send(CaptureEvent::Failed(error));
            }
        });
    }

    fn recorder_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Screen recorder");
        ui.label("Windows screen capture with local MP4 output.");
        ui.add_space(20.0);

        let elapsed = self.elapsed_before_pause
            + self
                .segment_started
                .map(|started| started.elapsed())
                .unwrap_or(Duration::ZERO);
        let seconds = elapsed.as_secs();
        let timer = format!(
            "{:02}:{:02}:{:02}",
            seconds / 3600,
            (seconds / 60) % 60,
            seconds % 60
        );

        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(420.0);
            ui.vertical_centered(|ui| {
                ui.add_space(12.0);
                ui.heading(timer);
                ui.label(match self.status {
                    RecorderStatus::Idle => "Ready",
                    RecorderStatus::Starting => "Starting capture…",
                    RecorderStatus::Recording => "Recording",
                    RecorderStatus::Paused => "Paused",
                    RecorderStatus::Stopping => "Finalizing MP4…",
                    RecorderStatus::Failed => "Capture failed",
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let can_start =
                        matches!(self.status, RecorderStatus::Idle | RecorderStatus::Failed);
                    if ui
                        .add_enabled(can_start, egui::Button::new("Start recording"))
                        .clicked()
                    {
                        self.start_recording();
                    }

                    let can_pause = matches!(
                        self.status,
                        RecorderStatus::Recording | RecorderStatus::Paused
                    );
                    if ui
                        .add_enabled(
                            can_pause,
                            egui::Button::new(if self.status == RecorderStatus::Paused {
                                "Resume"
                            } else {
                                "Pause"
                            }),
                        )
                        .clicked()
                    {
                        self.toggle_pause();
                    }

                    let can_stop = matches!(
                        self.status,
                        RecorderStatus::Starting
                            | RecorderStatus::Recording
                            | RecorderStatus::Paused
                    );
                    if ui
                        .add_enabled(can_stop, egui::Button::new("Stop"))
                        .clicked()
                    {
                        self.request_stop();
                    }
                });
                ui.add_space(8.0);
            });
        });

        ui.add_space(16.0);
        ui.heading("Recording setup");
        egui::Grid::new("recording_setup")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label("Capture source");
                ui.label("Primary monitor");
                ui.end_row();
                ui.label("Frame rate");
                ui.label("30 FPS target");
                ui.end_row();
                ui.label("Video");
                ui.label("H.264 / MP4 (Media Foundation)");
                ui.end_row();
                ui.label("Audio");
                ui.label("Disabled in this milestone");
                ui.end_row();
                ui.label("Save location");
                ui.label("Videos/CAPTURA");
                ui.end_row();
            });

        if let Some(path) = &self.output_path {
            ui.add_space(8.0);
            ui.label(format!("Output: {}", path.display()));
        }
        if let Some(error) = &self.last_error {
            ui.add_space(8.0);
            ui.colored_label(egui::Color32::LIGHT_RED, error);
        }
        if cfg!(not(windows)) {
            ui.add_space(8.0);
            ui.colored_label(
                egui::Color32::YELLOW,
                "The recording backend currently runs on Windows only.",
            );
        }
    }

    fn toggle_pause(&mut self) {
        match self.status {
            RecorderStatus::Recording => {
                if let Some(flag) = &self.pause_flag {
                    flag.store(true, Ordering::SeqCst);
                }
                if let Some(started) = self.segment_started.take() {
                    self.elapsed_before_pause += started.elapsed();
                }
                self.status = RecorderStatus::Paused;
            }
            RecorderStatus::Paused => {
                if let Some(flag) = &self.pause_flag {
                    flag.store(false, Ordering::SeqCst);
                }
                self.segment_started = Some(Instant::now());
                self.status = RecorderStatus::Recording;
            }
            _ => {}
        }
    }

    fn request_stop(&mut self) {
        if let Some(flag) = &self.stop_flag {
            flag.store(true, Ordering::SeqCst);
            self.status = RecorderStatus::Stopping;
        }
    }
}
