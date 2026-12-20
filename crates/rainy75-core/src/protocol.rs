use crate::error::{RainyError, Result};

/// WOB Rainy75 V2 ("RainyRT") USB & 2.4G VID/PID identifiers.
pub const VENDOR_ID: u16 = 0x36B0;
pub const PID_USB: u16 = 0x3075;
pub const PID_RECEIVER: u16 = 0x3071;

/// Vendor-defined HID interface matching rules (WOBHub getRainyRTConnection).
pub const HID_USAGE_PAGE: u16 = 0xFF60;
pub const HID_USAGE: u16 = 0x0061;
pub const HID_REPORT_ID: u8 = 0x00;
pub const HID_REPORT_PAYLOAD_SIZE: usize = 256;

/// Frame envelope delimiters.
pub const FRAME_START: u8 = 0xBE;
pub const FRAME_END: u8 = 0xED;

/// Max parameter data bytes per single E3/E4 packet.
pub const MAX_PACKET_DATA_BYTES: usize = 245;
pub const CHUNK_ALIGN_BASE: usize = 240;

/// Hardware dimensions & limits.
pub const PROFILE_COUNT: usize = 4;
pub const LAYER_COUNT: usize = 6;
pub const KEY_COUNT_PHYSICAL: usize = 81;
pub const KEY_COUNT_TOTAL: usize = 84; // 0..80 physical + 81 knob press + 82 CW + 83 CCW
pub const LED_COUNT_KEYS: usize = 82; // 0..45 keys + 46 caps companion + 47..81 keys 46..80
pub const CAPS_KEY_INDEX: usize = 45;
pub const CAPS_LIGHT_INDEX: usize = 45;
pub const CAPS_INDICATOR_LIGHT_INDEX: usize = 46;
pub const MATRIX_LED_COUNT: usize = 49; // 7x7
pub const ADVANCED_KEY_SLOTS: usize = 40; // slot 0 reserved for firmware knob hold
pub const MACRO_SLOTS: usize = 20;
pub const MACRO_BINDING_SLOTS: usize = 40;
pub const MACRO_POOL_BYTES: usize = 6556;
pub const MACRO_ACTION_BYTES: usize = 5;
pub const MACRO_MAX_ACTIONS: usize = MACRO_POOL_BYTES / MACRO_ACTION_BYTES; // 1311

/// Pacing & timeout constants (milliseconds) from WOBHub RainyRT runtime.
pub const TIMEOUT_CONTROL_USB_MS: u64 = 1500;
pub const TIMEOUT_CONTROL_WIRELESS_MS: u64 = 2000;
pub const TIMEOUT_E4_READ_MS: u64 = 120;
pub const TIMEOUT_E4_READ_WIRELESS_MS: u64 = 220;
pub const WIRELESS_TX_MIN_GAP_MS: u64 = 10;
pub const WIRELESS_REOPEN_GAP_MS: u64 = 100;
pub const WIRELESS_E4_READ_GAP_MS: u64 = 50;
pub const LOAD_PACKET_RETRIES: usize = 3;

/// Command opcodes (`frame[1]`).
pub mod cmd {
    pub const REALTIME_RGB_USB: u8 = 0x0C;
    pub const IPS_COMMAND: u8 = 0x1A;
    pub const MAIN_VERSION_USB: u8 = 0x1D;
    pub const WIRELESS_ONLINE: u8 = 0x65;
    pub const WIRELESS_SESSION: u8 = 0x93;
    pub const BATTERY: u8 = 0xBB;
    pub const PROFILE_NOTIFY: u8 = 0xC0;
    pub const RECEIVER_VERSION: u8 = 0xD1;
    pub const FACTORY_RESET: u8 = 0xDF;
    pub const WRITE_PARAM: u8 = 0xE3;
    pub const READ_PARAM: u8 = 0xE4;
    pub const KEY_SCAN_CONTROL: u8 = 0xF7;
}

/// Parameter Data IDs (`0xE4` read / `0xE3` write).
pub mod data_id {
    pub const KEYMAP_LAYER_0: u8 = 0x02;
    pub const KEYMAP_LAYER_1: u8 = 0x03;
    pub const KEYMAP_LAYER_2: u8 = 0x04;
    pub const KEYMAP_LAYER_3: u8 = 0x05;
    pub const KEYMAP_LAYER_4: u8 = 0x06;
    pub const KEYMAP_LAYER_5: u8 = 0x07;
    pub const ADVANCED_KEY_MODES: u8 = 0x08;
    pub const ADVANCED_KEY_RECORDS: u8 = 0x09;
    pub const MACRO_BINDING_KEYS: u8 = 0x0A;
    pub const MACRO_BINDING_RECORDS: u8 = 0x0B;

    pub const KEY_CUSTOM_RGB: u8 = 0x30;
    pub const KEY_STATIC_FLAGS: u8 = 0x31;
    pub const KEY_BACKLIGHT_EFFECT: u8 = 0x32;
    pub const MATRIX_CUSTOM_RGB: u8 = 0x36;
    pub const MATRIX_STATIC_FLAGS: u8 = 0x37;
    pub const MATRIX_EFFECT: u8 = 0x38;
    pub const REALTIME_RGB565: u8 = 0x3F;

    pub const PRESS_DEBOUNCE: u8 = 0x41;
    pub const RELEASE_DEBOUNCE: u8 = 0x42;
    pub const PROFILE_NAMES: u8 = 0x43;
    pub const MAIN_FW_VERSION: u8 = 0x44;
    pub const ACTIVE_PROFILE: u8 = 0x45;
    pub const EXTRA_PROFILES_ENABLE: u8 = 0x46;
    pub const SLEEP_TIMERS: u8 = 0x47;
    pub const LOW_BATTERY_THRESHOLD: u8 = 0x48;
    pub const POLLING_RATE: u8 = 0x4E;

    pub const MACRO_ENABLED: u8 = 0x50;
    pub const MACRO_ACTION_COUNTS: u8 = 0x51;
    pub const MACRO_BYTE_OFFSETS: u8 = 0x52;
    pub const MACRO_ACTION_POOL: u8 = 0x53;

    pub const TOTAL_KEY_PRESSES: u8 = 0x81;
    pub const TOTAL_RUNTIME_SECS: u8 = 0x82;
    pub const TOP_RIGHT_MODULE: u8 = 0x83;
    pub const IPS_ACK: u8 = 0x84;
    pub const IPS_FW_VERSION: u8 = 0x86;
    pub const MAC_AND_WINLOCK: u8 = 0x87;

    pub fn keymap_layer(layer: u8) -> u8 {
        KEYMAP_LAYER_0 + layer
    }
}

/// Compute RainyRT SUM16 checksum (little-endian sum of bytes modulo 65536).
pub fn sum16(bytes: &[u8]) -> u16 {
    bytes
        .iter()
        .fold(0u16, |acc, &b| acc.wrapping_add(b as u16))
}

/// Convert RGB888 to RainyRT packed RGB565 (little-endian u16).
pub fn rgb888_to_rgb565(r: u8, g: u8, b: u8) -> u16 {
    (((r as u16) & 0xF8) << 8) | (((g as u16) & 0xFC) << 3) | ((b as u16) >> 3)
}

/// Convert RainyRT packed RGB565 back to RGB888.
pub fn rgb565_to_rgb888(packed: u16) -> [u8; 3] {
    let r5 = ((packed >> 11) & 0x1F) as u8;
    let g6 = ((packed >> 5) & 0x3F) as u8;
    let b5 = (packed & 0x1F) as u8;
    [
        (r5 << 3) | (r5 >> 2),
        (g6 << 2) | (g6 >> 4),
        (b5 << 3) | (b5 >> 2),
    ]
}

/// Map a physical key index (0..=80) to its primary LED index in 0..=81.
pub fn key_index_to_light_index(key_index: usize) -> Option<usize> {
    if key_index <= CAPS_KEY_INDEX {
        Some(key_index)
    } else if key_index < KEY_COUNT_PHYSICAL {
        Some(key_index + 1)
    } else {
        None
    }
}

/// Compute chunk size for E3/E4 transfers aligned to `element_size`.
pub fn chunk_size_for(remaining: usize, element_size: usize) -> usize {
    if remaining <= MAX_PACKET_DATA_BYTES {
        return remaining;
    }
    let elem = element_size.max(1);
    let aligned = (CHUNK_ALIGN_BASE / elem) * elem;
    aligned.max(elem).min(MAX_PACKET_DATA_BYTES)
}

/// Pad a logical frame into a 256-byte HID Report 0 payload.
pub fn pad_report(frame: &[u8]) -> Result<[u8; HID_REPORT_PAYLOAD_SIZE]> {
    if frame.len() > HID_REPORT_PAYLOAD_SIZE {
        return Err(RainyError::InvalidFrame(format!(
            "帧长度 {} 超出 256 字节限制",
            frame.len()
        )));
    }
    let mut out = [0u8; HID_REPORT_PAYLOAD_SIZE];
    out[..frame.len()].copy_from_slice(frame);
    Ok(out)
}

/// Build an `0xE4` parameter read request frame (10 bytes).
pub fn build_read_param_frame(data_id: u8, offset: u16, len: u8) -> [u8; 10] {
    let off = offset.to_le_bytes();
    let mut frame = [
        FRAME_START,
        cmd::READ_PARAM,
        10,
        data_id,
        len,
        off[0],
        off[1],
        0,
        0,
        FRAME_END,
    ];
    let checksum = sum16(&frame[..7]).to_le_bytes();
    frame[7] = checksum[0];
    frame[8] = checksum[1];
    frame
}

/// Build an `0xE3` parameter write request frame (`10 + data.len()` bytes).
pub fn build_write_param_frame(data_id: u8, offset: u16, data: &[u8]) -> Result<Vec<u8>> {
    if data.is_empty() || data.len() > MAX_PACKET_DATA_BYTES {
        return Err(RainyError::InvalidArgument(format!(
            "单包写入长度 {} 无效（要求 1..={}）",
            data.len(),
            MAX_PACKET_DATA_BYTES
        )));
    }
    let total_len = 10 + data.len();
    let off = offset.to_le_bytes();
    let mut frame = Vec::with_capacity(total_len);
    frame.push(FRAME_START);
    frame.push(cmd::WRITE_PARAM);
    frame.push(total_len as u8);
    frame.push(data_id);
    frame.push(data.len() as u8);
    frame.push(off[0]);
    frame.push(off[1]);
    frame.extend_from_slice(data);
    let checksum = sum16(&frame).to_le_bytes();
    frame.extend_from_slice(&checksum);
    frame.push(FRAME_END);
    Ok(frame)
}

/// Simple control frames.
pub const fn frame_scan_stop() -> [u8; 5] {
    [FRAME_START, cmd::KEY_SCAN_CONTROL, 5, 0x00, FRAME_END]
}

pub const fn frame_scan_resume() -> [u8; 5] {
    [FRAME_START, cmd::KEY_SCAN_CONTROL, 5, 0x01, FRAME_END]
}

pub const fn frame_wireless_online() -> [u8; 4] {
    [FRAME_START, cmd::WIRELESS_ONLINE, 4, FRAME_END]
}

pub const fn frame_wireless_session_start() -> [u8; 5] {
    [FRAME_START, cmd::WIRELESS_SESSION, 5, 0x01, FRAME_END]
}

pub const fn frame_wireless_session_end() -> [u8; 5] {
    [FRAME_START, cmd::WIRELESS_SESSION, 5, 0x00, FRAME_END]
}

pub const fn frame_battery_query() -> [u8; 4] {
    [FRAME_START, cmd::BATTERY, 4, FRAME_END]
}

pub const fn frame_battery_extended_query() -> [u8; 5] {
    [FRAME_START, cmd::BATTERY, 5, 0x00, FRAME_END]
}

pub const fn frame_main_version_usb() -> [u8; 4] {
    [FRAME_START, cmd::MAIN_VERSION_USB, 4, FRAME_END]
}

pub const fn frame_receiver_version() -> [u8; 4] {
    [FRAME_START, cmd::RECEIVER_VERSION, 4, FRAME_END]
}

pub const fn frame_factory_reset() -> [u8; 4] {
    [FRAME_START, cmd::FACTORY_RESET, 4, FRAME_END]
}

/// Build a USB-only send-only realtime RGB565 frame (`0x0C`, 170 bytes).
pub fn build_realtime_rgb_usb_frame(rgb565_bytes: &[u8; LED_COUNT_KEYS * 2]) -> [u8; 170] {
    let mut frame = [0u8; 170];
    frame[0] = FRAME_START;
    frame[1] = cmd::REALTIME_RGB_USB;
    frame[2] = 0xAA;
    frame[3..167].copy_from_slice(rgb565_bytes);
    let checksum = sum16(&frame[..167]).to_le_bytes();
    frame[167] = checksum[0];
    frame[168] = checksum[1];
    frame[169] = FRAME_END;
    frame
}

/// Parsed unsolicited or response frames from Rainy75 V2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedFrame {
    ReadParam {
        data_id: u8,
        offset: u16,
        data: Vec<u8>,
        checksum_received: u16,
        checksum_expected: u16,
    },
    WriteAck {
        status: u8,
    },
    ProfileNotify {
        profile: u8,
    },
    KeyScanAck {
        resumed: bool,
    },
    WirelessOnline {
        online: bool,
    },
    WirelessSession {
        active: bool,
    },
    Battery {
        percent: u8,
        charge_state: u8,
        extended_voltage_mv: Option<u16>,
    },
    MainVersionUsb([u8; 3]),
    ReceiverVersion([u8; 3]),
    FactoryResetAck,
    Unknown {
        cmd: u8,
        raw: Vec<u8>,
    },
}

/// Parse a 256-byte Rainy75 V2 HID input report (after stripping Report ID 0).
pub fn parse_input_report(buf: &[u8]) -> Result<ParsedFrame> {
    if buf.len() < 4 {
        return Err(RainyError::InvalidFrame("输入报告不足 4 字节".into()));
    }
    if buf[0] != FRAME_START {
        return Err(RainyError::InvalidFrame(format!(
            "起始字节错误：0x{:02X}",
            buf[0]
        )));
    }
    let opcode = buf[1];
    let declared_len = buf[2] as usize;

    // Special case: legacy 6-byte battery frame may report len == 0 with 0xED at index 5.
    if opcode == cmd::BATTERY
        && (declared_len == 0 || declared_len == 6)
        && buf.len() >= 6
        && buf[5] == FRAME_END
    {
        return Ok(ParsedFrame::Battery {
            percent: buf[3],
            charge_state: buf[4],
            extended_voltage_mv: None,
        });
    }

    if declared_len < 4 || declared_len > buf.len() {
        return Err(RainyError::InvalidFrame(format!(
            "命令 0x{opcode:02X} 帧长度 {declared_len} 非法"
        )));
    }
    if buf[declared_len - 1] != FRAME_END {
        return Err(RainyError::InvalidFrame(format!(
            "命令 0x{opcode:02X} 结束字节错误：0x{:02X}",
            buf[declared_len - 1]
        )));
    }

    let frame = &buf[..declared_len];
    match opcode {
        cmd::READ_PARAM => {
            if declared_len < 10 {
                return Err(RainyError::InvalidFrame("E4 响应长度小于 10".into()));
            }
            let data_id = frame[3];
            let data_len = frame[4] as usize;
            if declared_len != 10 + data_len {
                return Err(RainyError::InvalidFrame(format!(
                    "E4 长度不一致：declared={declared_len}, data_len={data_len}"
                )));
            }
            let offset = u16::from_le_bytes([frame[5], frame[6]]);
            let data = frame[7..7 + data_len].to_vec();
            let checksum_received =
                u16::from_le_bytes([frame[declared_len - 3], frame[declared_len - 2]]);
            let checksum_expected = sum16(&frame[..declared_len - 3]);
            Ok(ParsedFrame::ReadParam {
                data_id,
                offset,
                data,
                checksum_received,
                checksum_expected,
            })
        }
        cmd::WRITE_PARAM => {
            if declared_len != 5 {
                return Err(RainyError::InvalidFrame("E3 ACK 长度应为 5".into()));
            }
            Ok(ParsedFrame::WriteAck { status: frame[3] })
        }
        cmd::PROFILE_NOTIFY => {
            if declared_len != 5 {
                return Err(RainyError::InvalidFrame("C0 帧长度应为 5".into()));
            }
            Ok(ParsedFrame::ProfileNotify { profile: frame[3] })
        }
        cmd::KEY_SCAN_CONTROL => {
            if declared_len != 5 {
                return Err(RainyError::InvalidFrame("F7 帧长度应为 5".into()));
            }
            Ok(ParsedFrame::KeyScanAck {
                resumed: frame[3] != 0,
            })
        }
        cmd::WIRELESS_ONLINE => {
            if declared_len != 5 {
                return Err(RainyError::InvalidFrame("65 帧长度应为 5".into()));
            }
            Ok(ParsedFrame::WirelessOnline {
                online: frame[3] == 0x01,
            })
        }
        cmd::WIRELESS_SESSION => {
            if declared_len != 5 {
                return Err(RainyError::InvalidFrame("93 帧长度应为 5".into()));
            }
            Ok(ParsedFrame::WirelessSession {
                active: frame[3] != 0,
            })
        }
        cmd::BATTERY => {
            if declared_len == 10 || declared_len == 14 {
                let voltage = if declared_len == 14 {
                    Some(u16::from_le_bytes([frame[7], frame[8]]))
                } else {
                    None
                };
                Ok(ParsedFrame::Battery {
                    percent: frame[3],
                    charge_state: frame[4],
                    extended_voltage_mv: voltage,
                })
            } else {
                Err(RainyError::InvalidFrame(format!(
                    "BB 电池帧长度 {declared_len} 不受支持"
                )))
            }
        }
        cmd::MAIN_VERSION_USB => {
            if declared_len != 7 {
                return Err(RainyError::InvalidFrame("1D 帧长度应为 7".into()));
            }
            // Wire order is [v2, v1, v0] LE -> normalize to [v0, v1, v2] BE.
            Ok(ParsedFrame::MainVersionUsb([frame[5], frame[4], frame[3]]))
        }
        cmd::RECEIVER_VERSION => {
            if declared_len != 7 {
                return Err(RainyError::InvalidFrame("D1 帧长度应为 7".into()));
            }
            Ok(ParsedFrame::ReceiverVersion([frame[3], frame[4], frame[5]]))
        }
        cmd::FACTORY_RESET => Ok(ParsedFrame::FactoryResetAck),
        _ => Ok(ParsedFrame::Unknown {
            cmd: opcode,
            raw: frame.to_vec(),
        }),
    }
}

/// Format a 3-byte big-endian firmware version `[v0, v1, v2]` as `vX.YY`.
pub fn format_fw_version(v: [u8; 3]) -> String {
    let rev = ((v[0] as u32) << 16) | ((v[1] as u32) << 8) | (v[2] as u32);
    format!("v{}.{:02}", rev / 100, rev % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wire_examples_from_wobhub() {
        // Read active profile E4/0x45, offset 0, len 1 -> BE E4 0A 45 01 00 00 F2 01 ED
        assert_eq!(
            build_read_param_frame(0x45, 0, 1),
            [0xBE, 0xE4, 0x0A, 0x45, 0x01, 0x00, 0x00, 0xF2, 0x01, 0xED]
        );

        // Set polling rate to 1000 Hz (E3/0x4E, value 3) -> BE E3 0B 4E 01 00 00 03 FE 01 ED
        assert_eq!(
            build_write_param_frame(0x4E, 0, &[0x03]).unwrap(),
            vec![0xBE, 0xE3, 0x0B, 0x4E, 0x01, 0x00, 0x00, 0x03, 0xFE, 0x01, 0xED]
        );

        // Remap L0 Key 0 -> 'A' (4) -> BE E3 0C 02 02 00 00 04 00 B5 01 ED
        assert_eq!(
            build_write_param_frame(0x02, 0, &4i16.to_le_bytes()).unwrap(),
            vec![0xBE, 0xE3, 0x0C, 0x02, 0x02, 0x00, 0x00, 0x04, 0x00, 0xB5, 0x01, 0xED]
        );

        // Sleep timers light=300s, deep=600s -> BE E3 0E 47 04 00 00 2C 01 58 02 81 02 ED
        let mut sleep = [0u8; 4];
        sleep[0..2].copy_from_slice(&300u16.to_le_bytes());
        sleep[2..4].copy_from_slice(&600u16.to_le_bytes());
        assert_eq!(
            build_write_param_frame(0x47, 0, &sleep).unwrap(),
            vec![
                0xBE, 0xE3, 0x0E, 0x47, 0x04, 0x00, 0x00, 0x2C, 0x01, 0x58, 0x02, 0x81, 0x02, 0xED
            ]
        );

        // Read IPS version E4/0x86, offset 0, len 3 -> BE E4 0A 86 03 00 00 35 02 ED
        assert_eq!(
            build_read_param_frame(0x86, 0, 3),
            [0xBE, 0xE4, 0x0A, 0x86, 0x03, 0x00, 0x00, 0x35, 0x02, 0xED]
        );
    }

    #[test]
    fn test_parse_legacy_battery_and_e4() {
        let mut legacy_bat = [0u8; 256];
        legacy_bat[..6].copy_from_slice(&[0xBE, 0xBB, 0x00, 85, 2, 0xED]);
        assert_eq!(
            parse_input_report(&legacy_bat).unwrap(),
            ParsedFrame::Battery {
                percent: 85,
                charge_state: 2,
                extended_voltage_mv: None,
            }
        );

        let mut e4_rep = [0u8; 256];
        e4_rep[..11].copy_from_slice(&[
            0xBE, 0xE4, 0x0B, 0x45, 0x01, 0x00, 0x00, 0x00, 0xF3, 0x01, 0xED,
        ]);
        match parse_input_report(&e4_rep).unwrap() {
            ParsedFrame::ReadParam {
                data_id,
                offset,
                data,
                checksum_received,
                checksum_expected,
            } => {
                assert_eq!(data_id, 0x45);
                assert_eq!(offset, 0);
                assert_eq!(data, vec![0x00]);
                assert_eq!(checksum_received, checksum_expected);
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn test_rgb565_roundtrip_and_led_mapping() {
        let packed = rgb888_to_rgb565(255, 128, 0);
        let [r, g, b] = rgb565_to_rgb888(packed);
        assert!(r >= 248 && (124..=134).contains(&g) && b == 0);
        assert_eq!(key_index_to_light_index(45), Some(45));
        assert_eq!(key_index_to_light_index(46), Some(47));
        assert_eq!(key_index_to_light_index(80), Some(81));
        assert_eq!(key_index_to_light_index(81), None);
    }
}
