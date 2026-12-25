# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-25

### Changed
- Redesigned all seven native desktop pages with ice-blue and deep-sea themes, translucent panels, gradient controls, and separate battery and connection cards.
- Embedded Lucide icons and their license notices, and added layered keycaps with selection and RGB lighting halos.
- Added interactive HSV pickers for the keyboard backlight and per-key color brush, with cached gradients and the existing apply-to-device workflow.

### Added
- **Hotplug Auto-Reconnect & Interface Watch**: Background device worker automatically detects USB/2.4G plug-in, wake-from-sleep, or reboot recovery and reconnects without manual intervention while preserving zero idle UI wakeups.
- **Live Key Matrix Tester (`按键测试`)**: Pure-local real-time trigger diagnostic tab (works offline too, zero HID writes) displaying currently held keys, passed keys, per-key press counts, NKRO peak, and live event log.
- **Macro Editor Upgrade**: Live keyboard macro recording (real-interval vs. fixed-delay toggle, OS key-repeat deduplication, balanced key-up flush on stop, `Esc` shortcut), inline per-action millisecond delay editing, and expandable visual keyboard canvas binding picker.
- **USB Real-Time Lighting Engine (`0x0C` Volatile RAM Stream)**:
  - Pure-Rust 16-band logarithmic Goertzel audio spectrum analyzer (`rainy75-core::realtime_fx`) + Windows native WASAPI Loopback capture (`AudioLoopbackCapture`) for **Music Spectrum** and **Music Pulse** modes with 4 color palettes.
  - Windows native reusable GDI `16×7` desktop sampler (`ScreenSampler`) for **Screen Ambilight** with bilinear key mapping, saturation boost, and transient UAC/lock-screen tolerance.
  - Runs strictly on USB wired mode (`0x0C` volatile RAM, zero Flash wear), continues running smoothly in the background when minimized to tray, and lets firmware restore stock onboard lighting ~1.2 s after stopping.
- **Per-Key Independent Debounce (`0x41` / `0x42`)**: Added `Rainy75Client::set_debounce_key` and an interactive visual keyboard selector in Settings for fine-tuning individual key press/release debounce.
- **Visual Key Picking in Advanced Keys**: Embedded interactive keyboard canvas in the Advanced Keys editor with one-click Key 1 / Key 2 (SOCD) picking and distinct K1/K2 visual badges.

### Performance & Build
- Added `iced::widget::canvas::Cache` to `KeyboardCanvas` with an uncached 1-key hover overlay so mouse movement over the 81-key layout never rebuilds cached geometry.
- Updated `build.ps1` to recognize native `*gnullvm*` hosts directly alongside `*msvc*`.
- Added unit tests for `AudioSpectrumAnalyzer`, `RealtimeFxEngine` (including NaN/Inf resilience and Caps `#45/#46` parity), and Windows WASAPI/GDI capture lifecycle smoke tests.

## [0.1.0] - 2026-12-22

### Added
- Pure-Rust HID protocol library (`rainy75-core`) supporting WOB Rainy75 V2 (`RainyRT`) over USB (`0x36B0:0x3075`) and 2.4G wireless receiver (`0x36B0:0x3071`).
- Native Windows Overlapped HID transport via `windows-sys` with zero C/C++ build dependencies, plus a non-Windows stub (`hid_stub.rs`) enabling native protocol/fuzz testing on Linux and macOS.
- Pure-Rust native desktop client (`rainy75-gui`) built with `iced 0.13`, `tray-icon 0.28`, and `rfd 0.18`:
  - Interactive 81-key + 3-knob layout canvas across Layers 0–5 with firmware-reserved key protection.
  - 40-slot Advanced Keys editor (MT, TGL, SOCD, Key Override).
  - 34 built-in RGB effects, per-key static RGB with contiguous-run coalescing and Caps `#45/#46` sync, optional 7×7 LED matrix panel, and live `0x3F` preview.
  - 20 global macro slots (6,556-byte pool) and 40 profile macro bindings.
  - 4 onboard profiles with validated asynchronous JSON export/import.
  - Polling rate (1K–8K Hz), per-key press/release debounce, light/deep sleep timers, battery/voltage telemetry, Win lock, Mac mode, factory reset, theme switch, and Windows autostart/tray persistence.
- Read-only CLI utilities: `rainy75-probe` and `rainy75-stress`, plus 20,000-frame adversarial fuzz & robustness test suite.
- GitHub Actions CI (Linux core fast check + Windows full workspace check), tag-triggered Windows Release pipeline (`v*`) with `SHA256SUMS.txt`, Dependabot config, and engineering documentation (`docs/PROTOCOL.md`, `docs/ARCHITECTURE.md`, `CONTRIBUTING.md`, `SECURITY.md`).

### Performance & Security
- Replaced Electron (~346 MB / 457 MB RAM / 22% idle CPU) with an ~8.2 MB single executable (0.0% idle CPU via event-driven subscriptions; ~25 MB RAM minimized to tray).
- Hardened Win32 Overlapped IRP lifetime, `SetupDi` alignment/bounds, `transport_barrier` write lock, `v0.89` short-register checksum handling (~60 ms full hardware snapshot), and profile JSON macro-binding bounds/reserved-key validation.

### Changed
- Moved optional `rsproxy` mirror settings from tracked `.cargo/config.toml` to `.cargo/config.toml.example` (with `.cargo/config.toml` gitignored) so default builds use crates.io everywhere.

[Unreleased]: https://github.com/reuteouo-ctrl/rainy75-rs/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/reuteouo-ctrl/rainy75-rs/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/reuteouo-ctrl/rainy75-rs/releases/tag/v0.1.0
