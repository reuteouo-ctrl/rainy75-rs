# Contributing to Rainy75-RS

Thank you for your interest in contributing to **Rainy75-RS**!

## Hardware Safety First

Because this project communicates directly with mechanical keyboard flash memory over raw USB HID, every PR **must** follow these safety rules:

1. **No destructive hardware tests**: Automated tests and stress harnesses (`rainy75-probe`, `rainy75-stress`) must stay strictly **read-only** (`0xE4`, `0xBB`, `0x3F`, `0x65`, `0xD1`, `0x1D`). Never send `0xE3`, `0xF7`, `0xDF`, `0x87`, or `0xFC` in automated tests.
2. **Validate before `with_write_transaction`**: All user input and imported JSON must pass strict bounds/keycode validation *before* pausing keyboard matrix scan (`F7 00`).
3. **Preserve `transport_barrier`**: Never silently retry an unconfirmed write timeout. Lock the session and require explicit reconnection so stale ACKs cannot desynchronize flash writes.
4. **No OTA / Bootloader flashing without explicit design review**: Bootloader write paths (`0xFC` / `0x3079` / `0x3070` / `0x3078`) are intentionally out of scope for v0.x to eliminate bricking risk.

## Development Workflow

```powershell
# Format & lint
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings

# Run unit + 20,000-frame fuzz/robustness tests (cross-platform, no hardware required)
cargo test -p rainy75-core

# Read-only hardware smoke & stress verification (Windows only, requires Rainy75 V2)
cargo run -p rainy75-core --bin rainy75-probe
cargo run -p rainy75-core --bin rainy75-stress
```

> **Note for Linux / macOS contributors**: `rainy75-core` includes a non-Windows HID stub so `cargo test -p rainy75-core` and `cargo clippy -p rainy75-core --all-targets -- -D warnings` run natively without Windows.
>
> **Optional crates.io mirror (Mainland China)**: Copy `.cargo/config.toml.example` to `.cargo/config.toml` (gitignored) to enable the `rsproxy` sparse mirror.

## Commit Convention

We follow [Conventional Commits](https://www.conventionalcommits.org/):
- `feat:` new user-facing capability or protocol register support
- `fix:` bug fix or hardware compatibility quirk fix
- `perf:` latency, memory, or CPU optimization
- `docs:` protocol docs, architecture notes, README updates
- `test:` unit, fuzz, or read-only hardware stress tests
- `chore:` CI, dependencies, tooling
