use std::{
    path::PathBuf,
    sync::{Arc, atomic::AtomicBool, mpsc::Sender},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Debug)]
pub enum CaptureEvent {
    Started(PathBuf),
    Stopped(PathBuf),
    Failed(String),
}

pub fn default_output_path() -> PathBuf {
    let videos = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .map(|home| home.join("Videos"))
        .unwrap_or_else(std::env::temp_dir);
    videos.join("CAPTURA").join(format!(
        "captura-{}.mp4",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    ))
}

#[cfg(windows)]
mod windows_backend {
    use super::*;
    use std::sync::atomic::Ordering;
    use std::{thread, time::Duration};
    use windows_capture::{
        capture::{CaptureControl, Context, GraphicsCaptureApiHandler},
        encoder::{
            AudioSettingsBuilder, ContainerSettingsBuilder, VideoEncoder, VideoSettingsBuilder,
        },
        frame::Frame,
        graphics_capture_api::InternalCaptureControl,
        monitor::Monitor,
        settings::{
            ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
            MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
        },
    };

    struct CaptureFlags {
        output: PathBuf,
        paused: Arc<AtomicBool>,
        events: Sender<CaptureEvent>,
        width: u32,
        height: u32,
    }

    struct CaptureHandler {
        encoder: Option<VideoEncoder>,
        paused: Arc<AtomicBool>,
        events: Sender<CaptureEvent>,
        output: PathBuf,
    }

    impl GraphicsCaptureApiHandler for CaptureHandler {
        type Flags = CaptureFlags;
        type Error = Box<dyn std::error::Error + Send + Sync>;

        fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
            let flags = ctx.flags;
            let encoder = VideoEncoder::new(
                VideoSettingsBuilder::new(flags.width, flags.height)
                    .frame_rate(30)
                    .bitrate(4_000_000),
                AudioSettingsBuilder::default().disabled(true),
                ContainerSettingsBuilder::default(),
                &flags.output.to_string_lossy().to_string(),
            )?;
            let _ = flags
                .events
                .send(CaptureEvent::Started(flags.output.clone()));
            Ok(Self {
                encoder: Some(encoder),
                paused: flags.paused,
                events: flags.events,
                output: flags.output,
            })
        }

        fn on_frame_arrived(
            &mut self,
            frame: &mut Frame,
            _capture_control: InternalCaptureControl,
        ) -> Result<(), Self::Error> {
            if !self.paused.load(Ordering::SeqCst) {
                if let Some(encoder) = self.encoder.as_mut() {
                    encoder.send_frame(frame)?;
                }
            }
            Ok(())
        }

        fn on_closed(&mut self) -> Result<(), Self::Error> {
            Ok(())
        }
    }

    impl CaptureHandler {
        fn finish(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            if let Some(encoder) = self.encoder.take() {
                encoder.finish()?;
            }
            let _ = self.events.send(CaptureEvent::Stopped(self.output.clone()));
            Ok(())
        }
    }

    pub fn start(
        output: PathBuf,
        stop: Arc<AtomicBool>,
        paused: Arc<AtomicBool>,
        events: Sender<CaptureEvent>,
    ) -> Result<(), String> {
        std::fs::create_dir_all(output.parent().ok_or("Invalid output folder")?)
            .map_err(|e| format!("Could not create recording folder: {e}"))?;

        let monitor =
            Monitor::primary().map_err(|e| format!("Could not access the primary monitor: {e}"))?;
        let width = monitor
            .width()
            .map_err(|e| format!("Could not read monitor width: {e}"))?;
        let height = monitor
            .height()
            .map_err(|e| format!("Could not read monitor height: {e}"))?;

        let settings = Settings::new(
            monitor,
            CursorCaptureSettings::Default,
            DrawBorderSettings::Default,
            SecondaryWindowSettings::Default,
            MinimumUpdateIntervalSettings::Default,
            DirtyRegionSettings::Default,
            ColorFormat::Bgra8,
            CaptureFlags {
                output: output.clone(),
                paused,
                events: events.clone(),
                width,
                height,
            },
        );

        let control: CaptureControl<CaptureHandler, Box<dyn std::error::Error + Send + Sync>> =
            CaptureHandler::start_free_threaded(settings)
                .map_err(|e| format!("Could not start Windows screen capture: {e}"))?;

        while !stop.load(Ordering::SeqCst) && !control.is_finished() {
            thread::sleep(Duration::from_millis(40));
        }

        let callback = control.callback();
        control
            .stop()
            .map_err(|e| format!("Could not stop capture cleanly: {e}"))?;
        let mut handler = callback.lock();
        handler
            .finish()
            .map_err(|e| format!("Could not finalize MP4: {e}"))?;
        Ok(())
    }
}

#[cfg(windows)]
pub fn start_recording(
    output: PathBuf,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    events: Sender<CaptureEvent>,
) -> Result<(), String> {
    windows_backend::start(output, stop, paused, events)
}

#[cfg(not(windows))]
pub fn start_recording(
    _output: PathBuf,
    _stop: Arc<AtomicBool>,
    _paused: Arc<AtomicBool>,
    _events: Sender<CaptureEvent>,
) -> Result<(), String> {
    Err("CAPTURA screen recording is currently supported on Windows only.".to_string())
}
