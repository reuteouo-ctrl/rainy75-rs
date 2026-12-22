//! Non-Windows stub for the Win32 Overlapped HID transport.
//!
//! Allows pure-Rust protocol, keycode, layout, profile-validation, and fuzz/robustness
//! tests in `rainy75-core` to compile and run cleanly on Linux and macOS.

use crate::error::{RainyError, Result};
use crate::models::HidDeviceInfo;
use crate::protocol::HID_REPORT_PAYLOAD_SIZE;

const UNSUPPORTED_MSG: &str = "原生 Overlapped HID 传输仅支持 Windows 平台";

/// Enumerate connected Rainy75 V2 HID interfaces (unsupported on non-Windows hosts).
pub fn enumerate_devices() -> Result<Vec<HidDeviceInfo>> {
    Err(RainyError::Io(UNSUPPORTED_MSG.into()))
}

/// Stub HID transport for non-Windows compilation and pure-protocol testing.
pub struct WinHidTransport {
    info: HidDeviceInfo,
}

impl WinHidTransport {
    pub fn open(_info: HidDeviceInfo) -> Result<Self> {
        Err(RainyError::Io(UNSUPPORTED_MSG.into()))
    }

    pub fn info(&self) -> &HidDeviceInfo {
        &self.info
    }

    pub fn flush_input(&mut self) {}

    pub fn write_report(
        &mut self,
        _payload: &[u8; HID_REPORT_PAYLOAD_SIZE],
        _timeout_ms: u32,
    ) -> Result<()> {
        Err(RainyError::Io(UNSUPPORTED_MSG.into()))
    }

    pub fn read_report(
        &mut self,
        _timeout_ms: u32,
    ) -> Result<Option<[u8; HID_REPORT_PAYLOAD_SIZE]>> {
        Err(RainyError::Io(UNSUPPORTED_MSG.into()))
    }
}

/// Query whether Rainy75-RS is configured to launch on startup (always false on non-Windows).
pub fn get_autostart_state() -> (bool, bool) {
    (false, false)
}

/// Query whether Rainy75-RS is configured to launch on startup (always false on non-Windows).
pub fn get_autostart_enabled() -> bool {
    false
}

/// Enable or disable startup entry (unsupported on non-Windows).
pub fn set_autostart_enabled(_enabled: bool, _start_minimized: bool) -> Result<()> {
    Err(RainyError::Io(UNSUPPORTED_MSG.into()))
}
