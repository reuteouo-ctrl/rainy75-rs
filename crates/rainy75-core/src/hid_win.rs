use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::ptr::{addr_of, null, null_mut};

use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
    SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, HDEVINFO,
    SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
};
use windows_sys::Win32::Devices::HumanInterfaceDevice::{
    HidD_FlushQueue, HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetHidGuid,
    HidD_GetPreparsedData, HidD_GetProductString, HidP_GetCaps, HIDD_ATTRIBUTES, HIDP_CAPS,
    HIDP_STATUS_SUCCESS, PHIDP_PREPARSED_DATA,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_FILE_NOT_FOUND, ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE,
    HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, WriteFile, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE,
    OPEN_EXISTING,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
};
use windows_sys::Win32::System::Threading::{CreateEventW, ResetEvent, WaitForSingleObject};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};

use crate::error::{RainyError, Result};
use crate::models::{ConnectionKind, HidDeviceInfo};
use crate::protocol::{
    HID_REPORT_ID, HID_REPORT_PAYLOAD_SIZE, HID_USAGE, HID_USAGE_PAGE, PID_RECEIVER, PID_USB,
    VENDOR_ID,
};

fn to_wide_null(s: &str) -> Vec<u16> {
    OsString::from(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn os_to_wide_null(s: &std::ffi::OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

fn from_wide_null(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    OsString::from_wide(&buf[..len])
        .to_string_lossy()
        .into_owned()
}

struct DevInfoGuard(HDEVINFO);
impl Drop for DevInfoGuard {
    fn drop(&mut self) {
        unsafe {
            SetupDiDestroyDeviceInfoList(self.0);
        }
    }
}

struct RegKeyGuard(HKEY);
impl Drop for RegKeyGuard {
    fn drop(&mut self) {
        unsafe {
            RegCloseKey(self.0);
        }
    }
}

/// Enumerate all connected Rainy75 V2 HID interfaces matching VID 0x36B0,
/// PID 0x3075 (USB) or 0x3071 (2.4G Receiver), UsagePage 0xFF60, Usage 0x61,
/// and 256-byte Report 0 (+1 Report ID byte = 257).
pub fn enumerate_devices() -> Result<Vec<HidDeviceInfo>> {
    let mut devices = Vec::new();
    unsafe {
        let mut hid_guid: GUID = std::mem::zeroed();
        HidD_GetHidGuid(&mut hid_guid);

        let dev_info = SetupDiGetClassDevsW(
            &hid_guid,
            null(),
            null_mut(),
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        );
        if dev_info == INVALID_HANDLE_VALUE as HDEVINFO {
            return Err(RainyError::Io(format!(
                "SetupDiGetClassDevsW 失败 (err={})",
                GetLastError()
            )));
        }
        let _guard = DevInfoGuard(dev_info);

        let header_size = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>();
        let path_offset = std::mem::offset_of!(SP_DEVICE_INTERFACE_DETAIL_DATA_W, DevicePath);

        let mut index: u32 = 0;
        loop {
            let mut iface_data: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
            iface_data.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;

            if SetupDiEnumDeviceInterfaces(dev_info, null(), &hid_guid, index, &mut iface_data) == 0
            {
                break;
            }
            index += 1;

            let mut required_size: u32 = 0;
            SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                &iface_data,
                null_mut(),
                0,
                &mut required_size,
                null_mut(),
            );
            let req = required_size as usize;
            if req < header_size {
                continue;
            }

            // Allocate 4-byte aligned buffer (avoids alignment UB when casting to SP_DEVICE_INTERFACE_DETAIL_DATA_W).
            let mut detail_buf = vec![0u32; req.div_ceil(4)];
            let detail_ptr = detail_buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            (*detail_ptr).cbSize = header_size as u32;

            if SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                &iface_data,
                detail_ptr,
                required_size,
                null_mut(),
                null_mut(),
            ) == 0
            {
                continue;
            }

            // Use raw addr_of! (no &[u16; 1] reference provenance UB) and strictly bound scan to buffer size.
            let path_ptr = addr_of!((*detail_ptr).DevicePath) as *const u16;
            let max_u16s = req.saturating_sub(path_offset) / 2;
            let mut path_len = 0usize;
            while path_len < max_u16s && *path_ptr.add(path_len) != 0 {
                path_len += 1;
            }
            if path_len == 0 {
                continue;
            }
            let path_slice = std::slice::from_raw_parts(path_ptr, path_len);
            let path = OsString::from_wide(path_slice)
                .to_string_lossy()
                .into_owned();

            if let Some(info) = probe_device_path(&path) {
                devices.push(info);
            }
        }
    }

    // Prefer USB wired first, then 2.4G Receiver.
    devices.sort_by_key(|d| match d.kind {
        ConnectionKind::Usb => 0,
        ConnectionKind::Receiver24G => 1,
    });
    Ok(devices)
}

fn probe_device_path(path: &str) -> Option<HidDeviceInfo> {
    let wide = to_wide_null(path);
    unsafe {
        let handle = CreateFileW(
            wide.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            0,
            null_mut(),
        );
        if handle == INVALID_HANDLE_VALUE {
            return None;
        }

        let mut attrs: HIDD_ATTRIBUTES = std::mem::zeroed();
        attrs.Size = std::mem::size_of::<HIDD_ATTRIBUTES>() as u32;
        if HidD_GetAttributes(handle, &mut attrs) == 0 {
            CloseHandle(handle);
            return None;
        }

        if attrs.VendorID != VENDOR_ID {
            CloseHandle(handle);
            return None;
        }

        let kind = match attrs.ProductID {
            PID_USB => ConnectionKind::Usb,
            PID_RECEIVER => ConnectionKind::Receiver24G,
            _ => {
                CloseHandle(handle);
                return None;
            }
        };

        let mut preparsed: PHIDP_PREPARSED_DATA = 0;
        if HidD_GetPreparsedData(handle, &mut preparsed) == 0 {
            CloseHandle(handle);
            return None;
        }

        let mut caps: HIDP_CAPS = std::mem::zeroed();
        let status = HidP_GetCaps(preparsed, &mut caps);
        HidD_FreePreparsedData(preparsed);

        if status != HIDP_STATUS_SUCCESS {
            CloseHandle(handle);
            return None;
        }

        // Strict WOBHub matching: UsagePage 0xFF60, Usage 0x61, 256-byte report (+1 report ID = 257).
        if caps.UsagePage != HID_USAGE_PAGE
            || caps.Usage != HID_USAGE
            || caps.InputReportByteLength as usize != HID_REPORT_PAYLOAD_SIZE + 1
            || caps.OutputReportByteLength as usize != HID_REPORT_PAYLOAD_SIZE + 1
        {
            CloseHandle(handle);
            return None;
        }

        let mut name_buf = [0u16; 128];
        let product_name = if HidD_GetProductString(
            handle,
            name_buf.as_mut_ptr() as *mut _,
            (name_buf.len() * 2) as u32,
        ) != 0
        {
            let s = from_wide_null(&name_buf).trim().to_string();
            if s.is_empty() {
                default_product_name(kind)
            } else {
                s
            }
        } else {
            default_product_name(kind)
        };

        CloseHandle(handle);
        Some(HidDeviceInfo {
            path: path.to_string(),
            vendor_id: attrs.VendorID,
            product_id: attrs.ProductID,
            kind,
            product_name,
        })
    }
}

fn default_product_name(kind: ConnectionKind) -> String {
    match kind {
        ConnectionKind::Usb => "Rainy75 V2 (USB)".to_string(),
        ConnectionKind::Receiver24G => "Rainy75 V2 (2.4G Receiver)".to_string(),
    }
}

/// Pure-Rust Windows overlapped HID transport for Rainy75 V2 (256B Report 0).
pub struct WinHidTransport {
    handle: HANDLE,
    read_event: HANDLE,
    write_event: HANDLE,
    info: HidDeviceInfo,
}

// Win32 file/event handles are safe to move between threads when owned exclusively.
unsafe impl Send for WinHidTransport {}

impl WinHidTransport {
    pub fn open(info: HidDeviceInfo) -> Result<Self> {
        let wide = to_wide_null(&info.path);
        unsafe {
            let handle = CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                null_mut(),
            );
            if handle == INVALID_HANDLE_VALUE {
                return Err(RainyError::Io(format!(
                    "无法打开 HID 设备（err={}，请确认未同时运行官方 WOBHub 或权限受限）",
                    GetLastError()
                )));
            }

            let read_event = CreateEventW(null(), 1, 0, null());
            let write_event = CreateEventW(null(), 1, 0, null());
            if read_event.is_null() || write_event.is_null() {
                if !read_event.is_null() {
                    CloseHandle(read_event);
                }
                if !write_event.is_null() {
                    CloseHandle(write_event);
                }
                CloseHandle(handle);
                return Err(RainyError::Io("CreateEventW 失败".into()));
            }

            let _ = HidD_FlushQueue(handle);
            Ok(Self {
                handle,
                read_event,
                write_event,
                info,
            })
        }
    }

    pub fn info(&self) -> &HidDeviceInfo {
        &self.info
    }

    pub fn flush_input(&mut self) {
        unsafe {
            let _ = HidD_FlushQueue(self.handle);
        }
    }

    /// Send a 256-byte Report 0 payload with timeout (prepends Report ID 0x00).
    pub fn write_report(
        &mut self,
        payload: &[u8; HID_REPORT_PAYLOAD_SIZE],
        timeout_ms: u32,
    ) -> Result<()> {
        let mut wire = [0u8; HID_REPORT_PAYLOAD_SIZE + 1];
        wire[0] = HID_REPORT_ID;
        wire[1..].copy_from_slice(payload);

        unsafe {
            let _ = ResetEvent(self.write_event);
            let mut ov: OVERLAPPED = std::mem::zeroed();
            ov.hEvent = self.write_event;
            let mut written: u32 = 0;

            let ok = WriteFile(
                self.handle,
                wire.as_ptr(),
                wire.len() as u32,
                null_mut(),
                &mut ov,
            );
            if ok != 0 {
                if GetOverlappedResult(self.handle, &ov, &mut written, 0) == 0 {
                    return Err(RainyError::Disconnected(format!(
                        "WriteFile 同步结果失败 (err={})",
                        GetLastError()
                    )));
                }
            } else {
                let err = GetLastError();
                if err != ERROR_IO_PENDING {
                    return Err(RainyError::Disconnected(format!(
                        "WriteFile 失败 (err={err})"
                    )));
                }
                let wait = WaitForSingleObject(self.write_event, timeout_ms);
                if wait == WAIT_OBJECT_0 {
                    if GetOverlappedResult(self.handle, &ov, &mut written, 0) == 0 {
                        return Err(RainyError::Disconnected(format!(
                            "WriteFile 完成失败 (err={})",
                            GetLastError()
                        )));
                    }
                } else {
                    let wait_err = GetLastError();
                    let _ = CancelIoEx(self.handle, &ov);
                    // Unconditionally wait for kernel IRP completion/cancellation before popping stack `ov`/`wire`!
                    let completed = GetOverlappedResult(self.handle, &ov, &mut written, 1);
                    if completed != 0 && written as usize == wire.len() {
                        // I/O raced and succeeded right before CancelIoEx took effect.
                        return Ok(());
                    }
                    if wait == WAIT_TIMEOUT {
                        return Err(RainyError::Timeout(format!(
                            "sendReport 写入超时 ({timeout_ms} ms)"
                        )));
                    }
                    return Err(RainyError::Io(format!(
                        "WriteFile 等待失败 (wait={wait}, err={wait_err})"
                    )));
                }
            }

            if written as usize != wire.len() {
                return Err(RainyError::Io(format!(
                    "HID 写入字节数不完整：{written}/{}",
                    wire.len()
                )));
            }
            Ok(())
        }
    }

    /// Read one 256-byte Report 0 payload (stripping Report ID byte 0).
    /// Returns `Ok(None)` on timeout.
    pub fn read_report(
        &mut self,
        timeout_ms: u32,
    ) -> Result<Option<[u8; HID_REPORT_PAYLOAD_SIZE]>> {
        let mut wire = [0u8; HID_REPORT_PAYLOAD_SIZE + 1];
        unsafe {
            let _ = ResetEvent(self.read_event);
            let mut ov: OVERLAPPED = std::mem::zeroed();
            ov.hEvent = self.read_event;
            let mut read_bytes: u32 = 0;

            let ok = ReadFile(
                self.handle,
                wire.as_mut_ptr(),
                wire.len() as u32,
                null_mut(),
                &mut ov,
            );
            if ok != 0 {
                if GetOverlappedResult(self.handle, &ov, &mut read_bytes, 0) == 0 {
                    return Err(RainyError::Disconnected(format!(
                        "ReadFile 同步结果失败 (err={})",
                        GetLastError()
                    )));
                }
            } else {
                let err = GetLastError();
                if err != ERROR_IO_PENDING {
                    return Err(RainyError::Disconnected(format!(
                        "ReadFile 失败 (err={err})"
                    )));
                }
                let wait = WaitForSingleObject(self.read_event, timeout_ms);
                if wait == WAIT_OBJECT_0 {
                    if GetOverlappedResult(self.handle, &ov, &mut read_bytes, 0) == 0 {
                        return Err(RainyError::Disconnected(format!(
                            "ReadFile 完成失败 (err={})",
                            GetLastError()
                        )));
                    }
                } else {
                    let wait_err = GetLastError();
                    let _ = CancelIoEx(self.handle, &ov);
                    // Unconditionally wait for kernel IRP completion/cancellation before popping stack `ov`/`wire`!
                    let completed = GetOverlappedResult(self.handle, &ov, &mut read_bytes, 1);
                    if completed != 0 && read_bytes as usize > HID_REPORT_PAYLOAD_SIZE {
                        // Valid report arrived right before cancellation; preserve instead of dropping it.
                        let mut payload = [0u8; HID_REPORT_PAYLOAD_SIZE];
                        payload.copy_from_slice(&wire[1..=HID_REPORT_PAYLOAD_SIZE]);
                        return Ok(Some(payload));
                    }
                    if wait == WAIT_TIMEOUT {
                        return Ok(None);
                    }
                    return Err(RainyError::Io(format!(
                        "ReadFile 等待失败 (wait={wait}, err={wait_err})"
                    )));
                }
            }

            if (read_bytes as usize) < HID_REPORT_PAYLOAD_SIZE + 1 {
                return Err(RainyError::InvalidFrame(format!(
                    "HID 读取字节数不足：{read_bytes}"
                )));
            }
            let mut payload = [0u8; HID_REPORT_PAYLOAD_SIZE];
            payload.copy_from_slice(&wire[1..=HID_REPORT_PAYLOAD_SIZE]);
            Ok(Some(payload))
        }
    }
}

impl Drop for WinHidTransport {
    fn drop(&mut self) {
        unsafe {
            if !self.read_event.is_null() {
                CloseHandle(self.read_event);
            }
            if !self.write_event.is_null() {
                CloseHandle(self.write_event);
            }
            if self.handle != INVALID_HANDLE_VALUE && !self.handle.is_null() {
                CloseHandle(self.handle);
            }
        }
    }
}

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const AUTOSTART_VALUE_NAME: &str = "Rainy75RS";

/// Query whether Rainy75-RS is configured to launch on Windows startup,
/// and whether `--minimized` is present in its command line.
pub fn get_autostart_state() -> (bool, bool) {
    let subkey = to_wide_null(RUN_SUBKEY);
    let val_name = to_wide_null(AUTOSTART_VALUE_NAME);
    unsafe {
        let mut hkey = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return (false, false);
        }
        let _guard = RegKeyGuard(hkey);
        let mut data_len: u32 = 0;
        if RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut data_len,
        ) != 0
        {
            return (false, false);
        }
        if data_len == 0 {
            return (true, false);
        }
        let mut buf = vec![0u16; (data_len as usize).div_ceil(2)];
        if RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            null_mut(),
            null_mut(),
            buf.as_mut_ptr() as *mut u8,
            &mut data_len,
        ) != 0
        {
            return (true, false);
        }
        let cmd = from_wide_null(&buf);
        (true, cmd.contains("--minimized"))
    }
}

/// Query whether Rainy75-RS is configured to launch on Windows startup.
pub fn get_autostart_enabled() -> bool {
    get_autostart_state().0
}

/// Enable or disable Windows startup entry for the current executable.
pub fn set_autostart_enabled(enabled: bool, start_minimized: bool) -> Result<()> {
    // Resolve exe path before opening registry key so no handle leaks on error.
    let cmd_wide = if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| RainyError::Io(format!("无法获取可执行文件路径：{e}")))?;
        let mut cmd = OsString::from("\"");
        cmd.push(exe.as_os_str());
        cmd.push("\"");
        if start_minimized {
            cmd.push(" --minimized");
        }
        Some(os_to_wide_null(&cmd))
    } else {
        None
    };

    let subkey = to_wide_null(RUN_SUBKEY);
    let val_name = to_wide_null(AUTOSTART_VALUE_NAME);
    unsafe {
        let mut hkey = null_mut();
        let rc = RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_WRITE, &mut hkey);
        if rc != 0 {
            return Err(RainyError::Io(format!(
                "无法打开开机自启注册表项 (err={rc})"
            )));
        }
        let _guard = RegKeyGuard(hkey);

        if let Some(wide) = cmd_wide {
            let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
            let r = RegSetValueExW(
                hkey,
                val_name.as_ptr(),
                0,
                REG_SZ,
                bytes.as_ptr(),
                bytes.len() as u32,
            );
            if r == 0 {
                Ok(())
            } else {
                Err(RainyError::Io(format!("写入开机自启项失败 (err={r})")))
            }
        } else {
            let r = RegDeleteValueW(hkey, val_name.as_ptr());
            if r == 0 || r == ERROR_FILE_NOT_FOUND {
                Ok(())
            } else {
                Err(RainyError::Io(format!("删除开机自启项失败 (err={r})")))
            }
        }
    }
}
