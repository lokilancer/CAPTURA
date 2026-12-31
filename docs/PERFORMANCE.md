# Performance and Compatibility

## Performance philosophy

CAPTURA targets a balanced experience: efficient defaults without removing useful creator features. Performance figures are goals until measured; the project must not claim unverified RAM, CPU, executable-size, or recording-quality numbers.

## Initial low-resource profile

- 1280x720 output
- 24 or 30 FPS
- H.264 where available
- Moderate bitrate / quality preset
- Webcam and magnifier composition disabled unless requested
- Bounded frame queues
- No background capture while idle

## Measurements to collect

For each test machine, record:
- Windows edition, version, and build
- CPU and RAM
- GPU and driver version
- Capture source and resolution
- FPS target and achieved frame rate
- Encoder selected
- CPU and memory usage
- Output file size and duration
- Dropped frames and audio drift

## Compatibility matrix

Test Windows 10 build 18363, a later supported Windows 10 release, and Windows 11 separately. Do not infer compatibility from compilation alone. Verify capture, encoding, audio, pause/resume, and clean shutdown on each target.
