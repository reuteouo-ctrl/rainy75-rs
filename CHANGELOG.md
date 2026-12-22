# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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

[Unreleased]: https://github.com/reuteouo-ctrl/rainy75-rs/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/reuteouo-ctrl/rainy75-rs/releases/tag/v0.1.0
