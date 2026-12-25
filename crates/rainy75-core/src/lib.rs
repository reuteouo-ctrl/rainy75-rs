pub mod device;
pub mod error;
#[cfg(windows)]
pub mod hid_win;
#[cfg(not(windows))]
#[path = "hid_stub.rs"]
pub mod hid_win;
pub mod keycodes;
pub mod layout;
pub mod models;
pub mod protocol;
pub mod realtime_fx;

pub use device::{DeviceEvent, ExportedProfile, Rainy75Client};
pub use error::{RainyError, Result};
pub use hid_win::{
    enumerate_devices, get_autostart_enabled, get_autostart_state, set_autostart_enabled,
};
pub use keycodes::{
    is_basic_output, is_valid_advanced_output, is_valid_keymap_output, keycode_display_name,
    keycode_short_label, KeycodeCategory, KEYCODE_CATALOG, KEYCODE_EMPTY, MODIFIER_BITS,
};
pub use layout::{
    default_keycode, default_layer_keycodes, is_firmware_reserved, key_position_name,
    ARROW_KEY_INDICES, BOARD_UNITS_H, BOARD_UNITS_W, DIGIT_KEY_INDICES, RAINY75_KEYS,
    RAINY75_KNOBS, WASD_KEY_INDICES,
};
pub use models::*;
pub use protocol::{
    format_fw_version, key_index_to_light_index, HID_REPORT_PAYLOAD_SIZE, KEY_COUNT_PHYSICAL,
    KEY_COUNT_TOTAL, LAYER_COUNT, LED_COUNT_KEYS, MACRO_BINDING_SLOTS, MACRO_MAX_ACTIONS,
    MACRO_SLOTS, MATRIX_LED_COUNT, PID_RECEIVER, PID_USB, PROFILE_COUNT, VENDOR_ID,
};
pub use realtime_fx::{
    AudioPalette, AudioSpectrumAnalyzer, RealtimeFxConfig, RealtimeFxEngine, RealtimeFxMode,
    SCREEN_GRID_H, SCREEN_GRID_LEN, SCREEN_GRID_W, SPECTRUM_BANDS,
};
