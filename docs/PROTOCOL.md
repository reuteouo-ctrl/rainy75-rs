# WOB Rainy75 V2 (`RainyRT`) HID Protocol Reference

This document summarizes the wire-level USB & 2.4G HID protocol implemented by `rainy75-core`.

## 1. Device Identification & HID Endpoint

| Interface | VID | PID | Usage Page | Usage | Report ID | Report Size |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| Rainy75 V2 (USB Wired) | `0x36B0` | `0x3075` | `0xFF60` | `0x0061` | `0` | 256 bytes (+1B Report ID on Windows = 257B) |
| Rainy75 V2 (2.4G Receiver) | `0x36B0` | `0x3071` | `0xFF60` | `0x0061` | `0` | 256 bytes (+1B Report ID on Windows = 257B) |

All outbound reports are zero-padded to 256 bytes and sent on Output Report `0`. Inbound frames arrive on Input Report `0`.

## 2. Frame Envelope & Checksum

```text
Offset   Byte        Meaning
[0]      0xBE        Start delimiter
[1]      CMD         Command opcode
[2]      LEN         Total logical frame length (including 0xBE and 0xED)
[3..L-2] PAYLOAD     Command payload (+ optional SUM16 LE at [L-3..L-2])
[L-1]    0xED        End delimiter
```

- **Endianness**: Multi-byte parameter fields (`offset`, `SUM16`, `keycode`, `delayMs`, `repeatCount`, `sleepSecs`) are **little-endian**. Firmware version `0x44` / `0xD1` is 3-byte **big-endian** (`rev = (v0<<16)|(v1<<8)|v2`, displayed as `v{rev/100}.{rev%100:02}`).
- **SUM16**: `sum16(bytes) = bytes.iter().fold(0u16, |s, &b| s.wrapping_add(b as u16))` stored as `u16 LE` at `[LEN-3, LEN-2]`.
- **Firmware `v0.89` Short-Register Quirk**: On certain short `0xE4` registers (`0x45`, `0x46`, `0x48`, `0x4E`, `0x83`, `0x87`, `0x84`, `0x86`), firmware computes the response checksum over an unzeroed shared request buffer. `rainy75-core` enforces strict framing (`0xBE`, `CMD`, `LEN`, `data_id`, `offset`, `data_len`, `0xED`) on every packet and matches WOBHub's checksum acceptance policy.

## 3. Core Command Opcodes (`CMD`)

| CMD | Description | Request | Response / Behavior |
| :---: | :--- | :--- | :--- |
| `0xE4` | Read parameter | `BE E4 0A <id> <len> <offLo> <offHi> <sumLo> <sumHi> ED` | `BE E4 <10+len> <id> <len> <offLo> <offHi> <data> <sumLo> <sumHi> ED` |
| `0xE3` | Write parameter | `BE E3 <10+len> <id> <len> <offLo> <offHi> <data> <sumLo> <sumHi> ED` | `BE E3 05 <status> ED` (`0x00` = OK; writing `0x45` ACKs via `0xC0`) |
| `0xC0` | Profile notification | Unsolicited / ACK to `E3/0x45` | `BE C0 05 <profile: 0..3> ED` |
| `0xF7` | Key-scan transaction | `BE F7 05 <0=pause \| 1=resume> ED` | `BE F7 05 <mode> ED` |
| `0x65` | 2.4G online check | `BE 65 04 ED` | `BE 65 05 <0=offline \| 1=online> ED` |
| `0x93` | 2.4G forwarding session | `BE 93 05 <1=start \| 0=end> ED` | Start ACKs `BE 93 05 01 ED`; End is send-only (receiver may push `93 00` on expiry) |
| `0xBB` | Battery telemetry | `BE BB 04 ED` or `BE BB 05 00 ED` (extended) | 6B / 10B / 14B (`percent`, `chargeState: 0=idle/1=full/2=charging`, optional `voltage_mV`) |
| `0x1D` | USB main FW version | `BE 1D 04 ED` | `BE 1D 07 <v2> <v1> <v0> ED` |
| `0xD1` | 2.4G receiver version | `BE D1 04 ED` | `BE D1 07 <v0> <v1> <v2> ED` |
| `0x0C` | USB realtime RGB565 | `BE 0C AA <164B RGB565> <sumLo> <sumHi> ED` | Send-only (USB wired) |
| `0xDF` | Factory reset | `BE DF 04 ED` | `BE DF 04 ED` (reboots keyboard) |

## 4. Transaction & Wireless Pacing Rules

1. **Chunking**: Max parameter payload per packet is `245` bytes (aligned to `floor(240 / elem_size) * elem_size` when multi-packet).
2. **Write Transactions**: Persistent `0xE3` writes (except `0x87` Mac/WinLock and `0x3F` realtime RGB) MUST be wrapped in `F7 00` (pause matrix scan) ... `F7 01` (resume scan).
3. **2.4G Wireless Forwarding**:
   - Check online (`0x65`) → open session (`93 01`) → run reads/writes → close session (`93 00`).
   - Pacing: `>= 10 ms` between outbound frames, `>= 50 ms` between consecutive `0xE4` reads, `>= 100 ms` cooldown after `93 00` before reopening `93 01`.
4. **Transport Barrier**: Any unconfirmed write timeout or failed `F7 01` scan-resume locks the session (`transport_barrier`) until reconnect so delayed ACKs can never mis-correlate.

## 5. Parameter Data ID Map (`0xE4` / `0xE3`)

| Data ID | Description | Element | Count | Scope | Notes |
| :---: | :--- | :---: | :---: | :---: | :--- |
| `0x02..0x07` | Keymap Layers 0..5 | 2B (`i16 LE`) | 84 | Profile | `0..80` physical keys, `81` knob press, `82` CW, `83` CCW |
| `0x08` / `0x09` | Advanced Keys (view / records) | 1B / 12B | 40 | Profile | Slot `0` reserved for firmware knob hold; modes `1=MT, 2=TGL, 3=SOCD, 4=Override` |
| `0x0A` / `0x0B` | Macro Bindings (view / records) | 1B / 8B | 40 | Profile | Write `0xFF` to `0x0A[slot]` to clear binding & keymap cell |
| `0x30` / `0x31` | Per-Key Static RGB / Flags | 3B / 1B | 82 | Profile | LED `45` = Caps, LED `46` = Caps companion indicator; keys `46..80` map to LED `47..81` |
| `0x32` | Main Backlight Effect | 8B | 1 | Profile | `b[0] = (mode<<2) \| enabled`, `H`, `S`, `V (0..240)`, `speed`, `dir`, `reserved`, `colorMode` |
| `0x36..0x38` | 7×7 Matrix RGB / Flags / Effect | 3B / 1B / 8B | 49 / 49 / 1 | Profile | Active when `0x83 == 2` |
| `0x3F` | Realtime RGB565 RAM | 2B (`u16 LE`) | 82 | Live | Used for live preview readback & streaming |
| `0x41` / `0x42` | Press / Release Debounce (ms) | 1B | 81 | Global | Per-key `0..255` ms |
| `0x44` / `0x45` / `0x46` | Main FW / Active Profile / P3-P4 Enable | 4B / 1B / 1B | 1 / 1 / 2 | Global | `0x44` = `[v0, v1, v2, activeProfile]` |
| `0x47` | Light & Deep Sleep Timers (s) | 2B (`u16 LE`) | 2 | Global | `0` = never; if both > 0, `light <= deep` |
| `0x48` / `0x4E` | Low-Bat Threshold / Polling Rate | 1B | 1 | Global | `0x4E`: `0=8K, 1=4K, 2=2K, 3=1K Hz` |
| `0x50..0x53` | Global Macros (enable/count/offset/pool) | 1B/2B/2B/1B | 20/20/20/6556 | Global | 5B/action (`i16 key, u8 pressed, u16 delay_ms`); max 1,311 actions |
| `0x81` / `0x82` | Cumulative Keypresses / Uptime (s) | 8B (`u64 LE`) | 1 | Global | Read-only counters |
| `0x83` / `0x86` | Top-Right Module / IPS FW Version | 1B / 3B | 1 | Global | `0x83`: `0=None, 1=IPS, 2=7×7 Matrix` |
| `0x87` | Mac Mode & Win Lock | 1B | 2 | Global | **No `F7` bracket**; toggling Mac mode reboots keyboard |
