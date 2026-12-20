use crate::keycodes::KEYCODE_EMPTY;
use crate::protocol::{KEY_COUNT_PHYSICAL, KEY_COUNT_TOTAL};

#[derive(Debug, Clone, Copy)]
pub struct PhysicalKey {
    pub index: u8,
    pub led_index: u8,
    pub legend: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub default_win_l0: i16,
    pub default_mac_l0: i16,
    pub default_l1: i16,
}

#[derive(Debug, Clone, Copy)]
pub struct KnobControl {
    pub index: u8,
    pub label_zh: &'static str,
    pub short_label: &'static str,
    pub default_keycode: i16,
}

pub const BOARD_UNITS_W: f32 = 16.0;
pub const BOARD_UNITS_H: f32 = 6.25;

pub const RAINY75_KNOBS: [KnobControl; 3] = [
    KnobControl { index: 81, label_zh: "旋钮按压", short_label: "按压", default_keycode: 203 },
    KnobControl { index: 82, label_zh: "旋钮顺时针", short_label: "右转", default_keycode: 201 },
    KnobControl { index: 83, label_zh: "旋钮逆时针", short_label: "左转", default_keycode: 202 },
];

/// Exact 81-key physical geometry & default bindings for WOB Rainy75 V2 ("RainyRT").
pub const RAINY75_KEYS: [PhysicalKey; KEY_COUNT_PHYSICAL] = [
    // Row 0 (y = 0.0)
    PhysicalKey { index: 0, led_index: 0, legend: "Esc", x: 0.0, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 41, default_mac_l0: 41, default_l1: 319 },
    PhysicalKey { index: 1, led_index: 1, legend: "F1", x: 1.25, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 58, default_mac_l0: 221, default_l1: 221 },
    PhysicalKey { index: 2, led_index: 2, legend: "F2", x: 2.25, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 59, default_mac_l0: 220, default_l1: 220 },
    PhysicalKey { index: 3, led_index: 3, legend: "F3", x: 3.25, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 60, default_mac_l0: 223, default_l1: 212 },
    PhysicalKey { index: 4, led_index: 4, legend: "F4", x: 4.25, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 61, default_mac_l0: 222, default_l1: 209 },
    PhysicalKey { index: 5, led_index: 5, legend: "F5", x: 5.5, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 62, default_mac_l0: 312, default_l1: 208 },
    PhysicalKey { index: 6, led_index: 6, legend: "F6", x: 6.5, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 63, default_mac_l0: 311, default_l1: 219 },
    PhysicalKey { index: 7, led_index: 7, legend: "F7", x: 7.5, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 64, default_mac_l0: 206, default_l1: 206 },
    PhysicalKey { index: 8, led_index: 8, legend: "F8", x: 8.5, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 65, default_mac_l0: 204, default_l1: 204 },
    PhysicalKey { index: 9, led_index: 9, legend: "F9", x: 9.75, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 66, default_mac_l0: 207, default_l1: 207 },
    PhysicalKey { index: 10, led_index: 10, legend: "F10", x: 10.75, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 67, default_mac_l0: 203, default_l1: 203 },
    PhysicalKey { index: 11, led_index: 11, legend: "F11", x: 11.75, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 68, default_mac_l0: 202, default_l1: 202 },
    PhysicalKey { index: 12, led_index: 12, legend: "F12", x: 12.75, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 69, default_mac_l0: 201, default_l1: 201 },
    PhysicalKey { index: 13, led_index: 13, legend: "Home", x: 14.0, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 74, default_mac_l0: 74, default_l1: 74 },
    PhysicalKey { index: 14, led_index: 14, legend: "End", x: 15.0, y: 0.0, w: 1.0, h: 1.0, default_win_l0: 77, default_mac_l0: 77, default_l1: 77 },

    // Row 1 (y = 1.25)
    PhysicalKey { index: 15, led_index: 15, legend: "~", x: 0.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 53, default_mac_l0: 53, default_l1: 53 },
    PhysicalKey { index: 16, led_index: 16, legend: "1", x: 1.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 30, default_mac_l0: 30, default_l1: 354 },
    PhysicalKey { index: 17, led_index: 17, legend: "2", x: 2.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 31, default_mac_l0: 31, default_l1: 355 },
    PhysicalKey { index: 18, led_index: 18, legend: "3", x: 3.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 32, default_mac_l0: 32, default_l1: 356 },
    PhysicalKey { index: 19, led_index: 19, legend: "4", x: 4.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 33, default_mac_l0: 33, default_l1: 357 },
    PhysicalKey { index: 20, led_index: 20, legend: "5", x: 5.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 34, default_mac_l0: 34, default_l1: 358 },
    PhysicalKey { index: 21, led_index: 21, legend: "6", x: 6.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 35, default_mac_l0: 35, default_l1: 35 },
    PhysicalKey { index: 22, led_index: 22, legend: "7", x: 7.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 36, default_mac_l0: 36, default_l1: 36 },
    PhysicalKey { index: 23, led_index: 23, legend: "8", x: 8.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 37, default_mac_l0: 37, default_l1: 37 },
    PhysicalKey { index: 24, led_index: 24, legend: "9", x: 9.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 38, default_mac_l0: 38, default_l1: 38 },
    PhysicalKey { index: 25, led_index: 25, legend: "0", x: 10.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 39, default_mac_l0: 39, default_l1: 39 },
    PhysicalKey { index: 26, led_index: 26, legend: "-", x: 11.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 45, default_mac_l0: 45, default_l1: 345 },
    PhysicalKey { index: 27, led_index: 27, legend: "+", x: 12.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 46, default_mac_l0: 46, default_l1: 349 },
    PhysicalKey { index: 28, led_index: 28, legend: "Bksp", x: 13.0, y: 1.25, w: 2.0, h: 1.0, default_win_l0: 42, default_mac_l0: 42, default_l1: 353 },
    PhysicalKey { index: 29, led_index: 29, legend: "Del", x: 15.0, y: 1.25, w: 1.0, h: 1.0, default_win_l0: 76, default_mac_l0: 76, default_l1: 315 },

    // Row 2 (y = 2.25)
    PhysicalKey { index: 30, led_index: 30, legend: "Tab", x: 0.0, y: 2.25, w: 1.5, h: 1.0, default_win_l0: 43, default_mac_l0: 43, default_l1: 43 },
    PhysicalKey { index: 31, led_index: 31, legend: "Q", x: 1.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 20, default_mac_l0: 20, default_l1: 20 },
    PhysicalKey { index: 32, led_index: 32, legend: "W", x: 2.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 26, default_mac_l0: 26, default_l1: 26 },
    PhysicalKey { index: 33, led_index: 33, legend: "E", x: 3.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 8, default_mac_l0: 8, default_l1: 8 },
    PhysicalKey { index: 34, led_index: 34, legend: "R", x: 4.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 21, default_mac_l0: 21, default_l1: 21 },
    PhysicalKey { index: 35, led_index: 35, legend: "T", x: 5.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 23, default_mac_l0: 23, default_l1: 23 },
    PhysicalKey { index: 36, led_index: 36, legend: "Y", x: 6.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 28, default_mac_l0: 28, default_l1: 28 },
    PhysicalKey { index: 37, led_index: 37, legend: "U", x: 7.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 24, default_mac_l0: 24, default_l1: 24 },
    PhysicalKey { index: 38, led_index: 38, legend: "I", x: 8.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 12, default_mac_l0: 12, default_l1: 12 },
    PhysicalKey { index: 39, led_index: 39, legend: "O", x: 9.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 18, default_mac_l0: 18, default_l1: 18 },
    PhysicalKey { index: 40, led_index: 40, legend: "P", x: 10.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 19, default_mac_l0: 19, default_l1: 19 },
    PhysicalKey { index: 41, led_index: 41, legend: "[", x: 11.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 47, default_mac_l0: 47, default_l1: 347 },
    PhysicalKey { index: 42, led_index: 42, legend: "]", x: 12.5, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 48, default_mac_l0: 48, default_l1: 346 },
    PhysicalKey { index: 43, led_index: 43, legend: "\\", x: 13.5, y: 2.25, w: 1.5, h: 1.0, default_win_l0: 49, default_mac_l0: 49, default_l1: 313 },
    PhysicalKey { index: 44, led_index: 44, legend: "PgUp", x: 15.0, y: 2.25, w: 1.0, h: 1.0, default_win_l0: 75, default_mac_l0: 75, default_l1: 75 },

    // Row 3 (y = 3.25) — LED index shifts by +1 after Caps (index 45 -> LED 45+46)
    PhysicalKey { index: 45, led_index: 45, legend: "Caps", x: 0.0, y: 3.25, w: 1.75, h: 1.0, default_win_l0: 57, default_mac_l0: 57, default_l1: 57 },
    PhysicalKey { index: 46, led_index: 47, legend: "A", x: 1.75, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 4, default_mac_l0: 4, default_l1: 351 },
    PhysicalKey { index: 47, led_index: 48, legend: "S", x: 2.75, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 22, default_mac_l0: 22, default_l1: 352 },
    PhysicalKey { index: 48, led_index: 49, legend: "D", x: 3.75, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 7, default_mac_l0: 7, default_l1: 7 },
    PhysicalKey { index: 49, led_index: 50, legend: "F", x: 4.75, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 9, default_mac_l0: 9, default_l1: 9 },
    PhysicalKey { index: 50, led_index: 51, legend: "G", x: 5.75, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 10, default_mac_l0: 10, default_l1: 10 },
    PhysicalKey { index: 51, led_index: 52, legend: "H", x: 6.75, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 11, default_mac_l0: 11, default_l1: 370 },
    PhysicalKey { index: 52, led_index: 53, legend: "J", x: 7.75, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 13, default_mac_l0: 13, default_l1: 13 },
    PhysicalKey { index: 53, led_index: 54, legend: "K", x: 8.75, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 14, default_mac_l0: 14, default_l1: 14 },
    PhysicalKey { index: 54, led_index: 55, legend: "L", x: 9.75, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 15, default_mac_l0: 15, default_l1: 15 },
    PhysicalKey { index: 55, led_index: 56, legend: ";", x: 10.75, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 51, default_mac_l0: 51, default_l1: 51 },
    PhysicalKey { index: 56, led_index: 57, legend: "'", x: 11.75, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 52, default_mac_l0: 52, default_l1: 52 },
    PhysicalKey { index: 57, led_index: 58, legend: "Enter", x: 12.75, y: 3.25, w: 2.25, h: 1.0, default_win_l0: 40, default_mac_l0: 40, default_l1: 322 },
    PhysicalKey { index: 58, led_index: 59, legend: "PgDn", x: 15.0, y: 3.25, w: 1.0, h: 1.0, default_win_l0: 78, default_mac_l0: 78, default_l1: 78 },

    // Row 4 (y = 4.25)
    PhysicalKey { index: 59, led_index: 60, legend: "LShift", x: 0.0, y: 4.25, w: 2.25, h: 1.0, default_win_l0: -7, default_mac_l0: -7, default_l1: -7 },
    PhysicalKey { index: 60, led_index: 61, legend: "Z", x: 2.25, y: 4.25, w: 1.0, h: 1.0, default_win_l0: 29, default_mac_l0: 29, default_l1: 29 },
    PhysicalKey { index: 61, led_index: 62, legend: "X", x: 3.25, y: 4.25, w: 1.0, h: 1.0, default_win_l0: 27, default_mac_l0: 27, default_l1: 27 },
    PhysicalKey { index: 62, led_index: 63, legend: "C", x: 4.25, y: 4.25, w: 1.0, h: 1.0, default_win_l0: 6, default_mac_l0: 6, default_l1: 6 },
    PhysicalKey { index: 63, led_index: 64, legend: "V", x: 5.25, y: 4.25, w: 1.0, h: 1.0, default_win_l0: 25, default_mac_l0: 25, default_l1: 25 },
    PhysicalKey { index: 64, led_index: 65, legend: "B", x: 6.25, y: 4.25, w: 1.0, h: 1.0, default_win_l0: 5, default_mac_l0: 5, default_l1: 5 },
    PhysicalKey { index: 65, led_index: 66, legend: "N", x: 7.25, y: 4.25, w: 1.0, h: 1.0, default_win_l0: 17, default_mac_l0: 17, default_l1: 17 },
    PhysicalKey { index: 66, led_index: 67, legend: "M", x: 8.25, y: 4.25, w: 1.0, h: 1.0, default_win_l0: 16, default_mac_l0: 16, default_l1: 16 },
    PhysicalKey { index: 67, led_index: 68, legend: ",", x: 9.25, y: 4.25, w: 1.0, h: 1.0, default_win_l0: 54, default_mac_l0: 54, default_l1: 54 },
    PhysicalKey { index: 68, led_index: 69, legend: ".", x: 10.25, y: 4.25, w: 1.0, h: 1.0, default_win_l0: 55, default_mac_l0: 55, default_l1: 55 },
    PhysicalKey { index: 69, led_index: 70, legend: "/", x: 11.25, y: 4.25, w: 1.0, h: 1.0, default_win_l0: 56, default_mac_l0: 56, default_l1: 56 },
    PhysicalKey { index: 70, led_index: 71, legend: "RShift", x: 12.25, y: 4.25, w: 1.75, h: 1.0, default_win_l0: -3, default_mac_l0: -3, default_l1: -3 },
    PhysicalKey { index: 71, led_index: 72, legend: "↑", x: 14.0, y: 4.25, w: 1.0, h: 1.0, default_win_l0: 82, default_mac_l0: 82, default_l1: 311 },

    // Row 5 (y = 5.25)
    PhysicalKey { index: 72, led_index: 73, legend: "LCtrl", x: 0.0, y: 5.25, w: 1.25, h: 1.0, default_win_l0: -8, default_mac_l0: -8, default_l1: -8 },
    PhysicalKey { index: 73, led_index: 74, legend: "LWin", x: 1.25, y: 5.25, w: 1.25, h: 1.0, default_win_l0: -5, default_mac_l0: -6, default_l1: 316 },
    PhysicalKey { index: 74, led_index: 75, legend: "LAlt", x: 2.5, y: 5.25, w: 1.25, h: 1.0, default_win_l0: -6, default_mac_l0: -5, default_l1: -6 },
    PhysicalKey { index: 75, led_index: 76, legend: "Space", x: 3.75, y: 5.25, w: 6.25, h: 1.0, default_win_l0: 44, default_mac_l0: 44, default_l1: 44 },
    PhysicalKey { index: 76, led_index: 77, legend: "Fn", x: 10.0, y: 5.25, w: 1.25, h: 1.0, default_win_l0: 401, default_mac_l0: 401, default_l1: 401 },
    PhysicalKey { index: 77, led_index: 78, legend: "RCtrl", x: 11.25, y: 5.25, w: 1.25, h: 1.0, default_win_l0: -4, default_mac_l0: -4, default_l1: -4 },
    PhysicalKey { index: 78, led_index: 79, legend: "←", x: 13.0, y: 5.25, w: 1.0, h: 1.0, default_win_l0: 80, default_mac_l0: 80, default_l1: 318 },
    PhysicalKey { index: 79, led_index: 80, legend: "↓", x: 14.0, y: 5.25, w: 1.0, h: 1.0, default_win_l0: 81, default_mac_l0: 81, default_l1: 312 },
    PhysicalKey { index: 80, led_index: 81, legend: "→", x: 15.0, y: 5.25, w: 1.0, h: 1.0, default_win_l0: 79, default_mac_l0: 79, default_l1: 317 },
];

pub const WASD_KEY_INDICES: [usize; 4] = [32, 46, 47, 48];
pub const DIGIT_KEY_INDICES: [usize; 10] = [16, 17, 18, 19, 20, 21, 22, 23, 24, 25];
pub const ARROW_KEY_INDICES: [usize; 4] = [71, 78, 79, 80];

/// Human-readable physical position name for any key index `0..=83`.
pub fn key_position_name(key_index: usize) -> String {
    if let Some(k) = RAINY75_KEYS.get(key_index) {
        k.legend.to_string()
    } else if let Some(knob) = RAINY75_KNOBS.iter().find(|k| k.index as usize == key_index) {
        knob.label_zh.to_string()
    } else {
        format!("Key #{key_index}")
    }
}

/// Default keycode for `(layer, key_index, mac_mode)`.
pub fn default_keycode(layer: u8, key_index: usize, mac_mode: bool) -> i16 {
    if let Some(knob) = RAINY75_KNOBS.iter().find(|k| k.index as usize == key_index) {
        return if layer == 0 {
            knob.default_keycode
        } else {
            KEYCODE_EMPTY
        };
    }
    let Some(k) = RAINY75_KEYS.get(key_index) else {
        return KEYCODE_EMPTY;
    };
    match layer {
        0 => {
            if mac_mode {
                k.default_mac_l0
            } else {
                k.default_win_l0
            }
        }
        1 => {
            if mac_mode && (1..=12).contains(&key_index) {
                k.default_win_l0
            } else if mac_mode && key_index == 73 {
                -6
            } else {
                k.default_l1
            }
        }
        _ => KEYCODE_EMPTY,
    }
}

/// Whether a cell is firmware-reserved (protected from arbitrary remapping on FW < v0.70,
/// and module shortcuts remain protected on Layer 1).
pub fn is_firmware_reserved(layer: u8, key_index: usize, main_fw_rev: u32) -> bool {
    let unlocked_v70 = main_fw_rev >= 70;
    match layer {
        0 => {
            if unlocked_v70 {
                false
            } else {
                (1..=12).contains(&key_index) || matches!(key_index, 73 | 74 | 76)
            }
        }
        1 => {
            if matches!(key_index, 26 | 27 | 41 | 42 | 44 | 58 | 68) {
                return true;
            }
            if unlocked_v70 {
                false
            } else {
                (1..=12).contains(&key_index)
                    || (16..=20).contains(&key_index)
                    || matches!(key_index, 0 | 28 | 29 | 43 | 46 | 47 | 51 | 57 | 71 | 73 | 78 | 79 | 80)
            }
        }
        3 if !unlocked_v70 => {
            matches!(
                key_index,
                23 | 24 | 25 | 37 | 38 | 39 | 40 | 52 | 53 | 54 | 55 | 57 | 65 | 66 | 67 | 68 | 69
            )
        }
        _ => false,
    }
}

pub fn default_layer_keycodes(layer: u8, mac_mode: bool) -> Vec<i16> {
    (0..KEY_COUNT_TOTAL)
        .map(|i| default_keycode(layer, i, mac_mode))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::key_index_to_light_index;

    #[test]
    fn test_layout_consistency() {
        for (i, k) in RAINY75_KEYS.iter().enumerate() {
            assert_eq!(k.index as usize, i);
            assert_eq!(k.led_index as usize, key_index_to_light_index(i).unwrap());
        }
    }
}
