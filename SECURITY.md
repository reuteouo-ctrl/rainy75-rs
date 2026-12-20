# Security & Hardware Safety Policy

## Supported Versions

| Version | Supported |
| ------- | --------- |
| `main` / `0.1.x` | Yes |

## Scope

We take both **host memory safety** (Win32 `unsafe` FFI in `hid_win.rs`) and **peripheral hardware safety** (preventing unintended flash writes, key-scan lockups, or invalid keycode injection) seriously.

Please report:
- Any `unsafe` Win32 FFI soundness issue (buffer overflow, unaligned access, Overlapped I/O use-after-free, handle leak).
- Any protocol bug that could leave a Rainy75 V2 keyboard stuck in scan-paused (`F7 00`) state, corrupt onboard macro/keymap flash, or accept unsafe imported JSON payloads.

## Reporting a Vulnerability

Please open a private security advisory on GitHub or contact the maintainer via GitHub Issues (avoid posting proof-of-concept payloads that could harm users' hardware before a fix is available).
