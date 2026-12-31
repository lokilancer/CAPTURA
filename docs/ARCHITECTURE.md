# CAPTURA Architecture

## Design principles

1. Keep the UI responsive while capture and encoding run on worker threads.
2. Keep capture, audio, encoding, storage, and UI concerns separated.
3. Make optional features idle when disabled.
4. Prefer operating-system capture and encoding APIs where practical.
5. Keep recordings local; network access must never be required to record.

## Planned component boundaries

- **Application/UI:** navigation, controls, settings, accessibility, and status.
- **Capture:** monitor/window/region selection and frame acquisition.
- **Video:** frame pacing, color conversion, encoding, and MP4 muxing.
- **Audio:** WASAPI loopback and microphone capture, device selection, and synchronization.
- **Magnifier:** lens rendering, cursor tracking, freeze-frame, and spotlight.
- **Overlay:** cursor emphasis, click indicators, annotations, and webcam composition.
- **Storage:** recording paths, metadata, recovery, and library indexing.
- **Settings:** validated configuration, profiles, and migration.

## Windows implementation strategy

The first Windows backend uses Windows Graphics Capture for primary-monitor acquisition and the library encoder for H.264 / MP4 output. DXGI Desktop Duplication remains the planned fallback for systems where the Graphics Capture path is unavailable. Windows 10 build 18363 is within the Graphics Capture API generation, but this project still requires real-device verification on the target GPU and driver.

The initial encoder path uses the Windows capture library, which wraps native Windows media encoding. Audio is disabled in this milestone. Hardware/software encoder capability detection and a controlled fallback remain future work.

Use WASAPI for system loopback and microphone input. Keep audio capture optional and report unavailable devices clearly.

## Threading model

The UI thread must not perform blocking capture or encoding work. A recording session should communicate with workers through bounded channels so slow encoders cannot cause unbounded memory growth. Every session must have explicit start, pause, resume, stop, and failure states.

## Resource controls

- Bound frame queues and audio buffers.
- Reuse frame buffers where possible.
- Avoid unnecessary frame copies.
- Expose quality and frame-rate presets.
- Stop optional overlays and magnifier work when disabled.
- Monitor free disk space before and during recording.

## Compatibility

Windows 10 build 18363 is a specific compatibility target for testing, not a guarantee. API availability, SDK target versions, GPU drivers, and encoder support must be verified on real hardware.
