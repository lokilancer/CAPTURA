# CAPTURA Roadmap

This roadmap is directional. A feature is complete only after implementation, tests, and documentation.

## v0.1 — Desktop foundation
- [x] Rust application manifest and entry point
- [x] Initial egui navigation shell
- [x] MIT license and repository documentation
- [ ] CI build on Windows
- [ ] Settings model and persistence
- [ ] Application icon and polished UI

## v0.2 — Screen capture
- [ ] Monitor enumeration
- [x] Primary-monitor capture via Windows Graphics Capture
- [ ] Window capture
- [ ] Region selection
- [x] Capture worker lifecycle with pause / stop control
- [ ] DXGI / Windows Graphics Capture capability evaluation

## v0.3 — Video recording
- [ ] Frame pacing and bounded queues
- [ ] H.264 encoder capability detection (runtime fallback still needed)
- [x] H.264 / MP4 output through the Windows capture encoder
- [x] Start / pause / resume / stop
- [x] Recording timer and output path
- [ ] Interrupted-session handling

## v0.4 — Audio
- [ ] WASAPI system loopback
- [ ] Microphone capture
- [ ] Device selection and level meter
- [ ] Audio/video synchronization
- [ ] Optional separate audio tracks

## v0.5 — Screen magnifier
- [ ] Circular lens
- [ ] Rectangular lens
- [ ] 1.5x / 2x / 3x / 4x zoom
- [ ] Cursor-follow and freeze mode
- [ ] Spotlight
- [ ] Optional magnifier composition in recordings

## v0.6 — Creator tools
- [ ] Cursor highlight and click indicators
- [ ] Countdown and auto-stop timer
- [ ] Screenshot capture
- [ ] Annotation overlay
- [ ] Optional webcam overlay
- [ ] Global keyboard shortcuts

## v0.7 — Recording library
- [ ] Local recording history
- [ ] Preview and metadata
- [ ] Basic trim workflow
- [ ] GIF export evaluation
- [ ] Recovery and disk-space warnings

## v0.8 — Optimization and compatibility
- [ ] CPU and memory profiling
- [ ] Long-duration recording tests
- [ ] Windows 10 build 18363 compatibility testing
- [ ] Low-memory mode
- [ ] Hardware/software encoder comparisons
- [ ] Multi-monitor testing

## v1.0 — Stable release
- [ ] Installer and portable package
- [ ] Signed release artifacts where available
- [ ] User documentation
- [ ] Security and privacy review
- [ ] Release notes and known-issues list

## Release rule

Do not advertise a feature as available until it works on a supported Windows configuration and has a documented test result.
