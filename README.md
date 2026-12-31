# CAPTURA

**Capture everything. Keep it lightweight.**

CAPTURA is an open-source, Rust-based desktop screen recorder project focused on efficient recording, a clean interface, and local-first privacy.

> **Status: Early development.** The current repository contains the initial desktop UI scaffold only. Screen capture, audio capture, encoding, and magnifier functionality are not implemented yet.

## Goals

- Lightweight operation for older and modern Windows PCs.
- Full-screen, window, and region capture.
- MP4 recording with H.264 encoding where supported.
- System audio and microphone capture.
- Built-in screen magnifier with cursor tracking and spotlight.
- Recording library, screenshots, hotkeys, and creator tools.
- No mandatory account and no automatic uploads.

## Technology

- Rust 2021
- egui / eframe desktop UI
- Windows capture APIs (planned)
- WASAPI audio capture (planned)
- Windows Media Foundation encoding (planned)

## Build

Install a current stable Rust toolchain, then run:

```powershell
git clone https://github.com/lokilancer/CAPTURA.git
cd CAPTURA
cargo run
```

For an optimized build:

```powershell
cargo build --release
```

## Compatibility

The first target is Windows 10 and Windows 11. Compatibility with older Windows 10 builds, including build 18363, must be verified during development. No compatibility guarantee is made yet.

## Roadmap

See [docs/ROADMAP.md](docs/ROADMAP.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Privacy

CAPTURA is designed to process recordings locally. Network features are not required for recording.

## License

CAPTURA is distributed under the MIT License. See [LICENSE](LICENSE).
