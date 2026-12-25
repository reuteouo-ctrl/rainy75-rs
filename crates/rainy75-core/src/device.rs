use std::thread;
use std::time::{Duration, Instant};

use log::{debug, warn};
use serde::{Deserialize, Serialize};

use crate::error::{RainyError, Result};
use crate::hid_win::{enumerate_devices, WinHidTransport};
use crate::keycodes::{
    is_basic_output, is_valid_advanced_output, is_valid_keymap_output, KEYCODE_MACRO_BASE,
};
use crate::layout::{default_layer_keycodes, is_firmware_reserved};
use crate::models::{
    AdvancedKeyRecord, BatteryInfo, ChargeState, ConnectionKind, DeviceSnapshot, FirmwareInfo,
    HidDeviceInfo, LightingConfig, MacroAction, MacroBinding, MacroSlot, PollingRate,
    SystemSettings, TopRightModule,
};
use crate::protocol::{
    build_read_param_frame, build_realtime_rgb_usb_frame, build_write_param_frame, chunk_size_for,
    data_id, frame_battery_extended_query, frame_battery_query, frame_factory_reset,
    frame_main_version_usb, frame_receiver_version, frame_scan_resume, frame_scan_stop,
    frame_wireless_online, frame_wireless_session_end, frame_wireless_session_start,
    key_index_to_light_index, pad_report, parse_input_report, rgb565_to_rgb888, rgb888_to_rgb565,
    sum16, ParsedFrame, ADVANCED_KEY_SLOTS, CAPS_INDICATOR_LIGHT_INDEX, CAPS_LIGHT_INDEX,
    KEY_COUNT_PHYSICAL, KEY_COUNT_TOTAL, LAYER_COUNT, LED_COUNT_KEYS, LOAD_PACKET_RETRIES,
    MACRO_ACTION_BYTES, MACRO_BINDING_SLOTS, MACRO_MAX_ACTIONS, MACRO_POOL_BYTES, MACRO_SLOTS,
    MATRIX_LED_COUNT, PROFILE_COUNT, TIMEOUT_CONTROL_USB_MS, TIMEOUT_CONTROL_WIRELESS_MS,
    TIMEOUT_E4_READ_MS, TIMEOUT_E4_READ_WIRELESS_MS, WIRELESS_E4_READ_GAP_MS,
    WIRELESS_REOPEN_GAP_MS, WIRELESS_TX_MIN_GAP_MS,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceEvent {
    Battery(BatteryInfo),
    ProfileChanged(u8),
    WirelessOnline(bool),
    WirelessSessionClosed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedProfile {
    pub schema_version: u32,
    pub device: String,
    pub keymap: Vec<Vec<i16>>,
    pub advanced_keys: Vec<AdvancedKeyRecord>,
    pub macro_bindings: Vec<MacroBinding>,
    pub key_lighting: LightingConfig,
    pub key_custom_rgb: Vec<[u8; 3]>,
    pub key_static_flags: Vec<bool>,
}

/// High-level Rainy75 V2 HID protocol client supporting USB wired & 2.4G wireless receiver.
pub struct Rainy75Client {
    transport: WinHidTransport,
    wireless_active: bool,
    wireless_online: Option<bool>,
    last_tx: Option<Instant>,
    last_wireless_close: Option<Instant>,
    last_e4_reply: Option<Instant>,
    transport_barrier: Option<String>,
    pub cached_battery: Option<BatteryInfo>,
    pub cached_profile: Option<u8>,
}

impl Rainy75Client {
    pub fn list_devices() -> Result<Vec<HidDeviceInfo>> {
        enumerate_devices()
    }

    pub fn connect_first() -> Result<Self> {
        let devices = enumerate_devices()?;
        let first = devices
            .into_iter()
            .next()
            .ok_or(RainyError::DeviceNotFound)?;
        Self::open(first)
    }

    pub fn open(info: HidDeviceInfo) -> Result<Self> {
        let transport = WinHidTransport::open(info)?;
        Ok(Self {
            transport,
            wireless_active: false,
            wireless_online: None,
            last_tx: None,
            last_wireless_close: None,
            last_e4_reply: None,
            transport_barrier: None,
            cached_battery: None,
            cached_profile: None,
        })
    }

    pub fn info(&self) -> &HidDeviceInfo {
        self.transport.info()
    }

    pub fn is_wireless(&self) -> bool {
        self.transport.info().kind == ConnectionKind::Receiver24G
    }

    fn control_timeout_ms(&self) -> u64 {
        if self.is_wireless() {
            TIMEOUT_CONTROL_WIRELESS_MS
        } else {
            TIMEOUT_CONTROL_USB_MS
        }
    }

    fn e4_timeout_ms(&self) -> u64 {
        if self.is_wireless() {
            TIMEOUT_E4_READ_WIRELESS_MS
        } else {
            TIMEOUT_E4_READ_MS
        }
    }

    fn ensure_no_barrier(&self) -> Result<()> {
        if let Some(reason) = &self.transport_barrier {
            return Err(RainyError::TransportBarrier(reason.clone()));
        }
        Ok(())
    }

    fn pace_tx(&mut self) {
        if self.is_wireless() {
            if let Some(prev) = self.last_tx {
                let gap = Duration::from_millis(WIRELESS_TX_MIN_GAP_MS);
                let elapsed = prev.elapsed();
                if elapsed < gap {
                    thread::sleep(gap - elapsed);
                }
            }
        }
    }

    fn send_frame(&mut self, frame: &[u8], timeout_ms: u64) -> Result<()> {
        self.pace_tx();
        let report = pad_report(frame)?;
        let res = self.transport.write_report(&report, timeout_ms as u32);
        self.last_tx = Some(Instant::now());
        res
    }

    fn handle_unsolicited(&mut self, parsed: &ParsedFrame) -> Option<DeviceEvent> {
        match *parsed {
            ParsedFrame::Battery {
                percent,
                charge_state,
                extended_voltage_mv,
            } => {
                let info = BatteryInfo {
                    percent,
                    charge_state: ChargeState::from_byte(charge_state),
                    voltage_mv: extended_voltage_mv,
                };
                self.cached_battery = Some(info);
                Some(DeviceEvent::Battery(info))
            }
            ParsedFrame::ProfileNotify { profile } => {
                if (profile as usize) < PROFILE_COUNT {
                    self.cached_profile = Some(profile);
                    Some(DeviceEvent::ProfileChanged(profile))
                } else {
                    warn!("忽略越界的配置通知: profile={profile}");
                    None
                }
            }
            ParsedFrame::WirelessOnline { online } => {
                self.wireless_online = Some(online);
                Some(DeviceEvent::WirelessOnline(online))
            }
            ParsedFrame::WirelessSession { active: false } => {
                self.wireless_active = false;
                self.last_wireless_close = Some(Instant::now());
                Some(DeviceEvent::WirelessSessionClosed)
            }
            _ => None,
        }
    }

    /// Poll for unsolicited notifications (battery, profile button switch, wireless status) while idle.
    pub fn poll_events(&mut self, timeout_ms: u32) -> Result<Vec<DeviceEvent>> {
        let mut events = Vec::new();
        let deadline = Instant::now() + Duration::from_millis(timeout_ms as u64);
        loop {
            let rem = deadline.saturating_duration_since(Instant::now());
            if rem.is_zero() && !events.is_empty() {
                break;
            }
            let wait = rem.as_millis().min(50) as u32;
            match self.transport.read_report(wait)? {
                Some(buf) => {
                    if let Ok(parsed) = parse_input_report(&buf) {
                        if let Some(ev) = self.handle_unsolicited(&parsed) {
                            events.push(ev);
                        }
                    }
                    if Instant::now() >= deadline {
                        break;
                    }
                }
                None => break,
            }
        }
        Ok(events)
    }

    fn wait_for<F>(&mut self, timeout_ms: u64, label: &str, mut matcher: F) -> Result<ParsedFrame>
    where
        F: FnMut(&ParsedFrame) -> bool,
    {
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(RainyError::Timeout(label.to_string()));
            }
            let wait_ms = remaining.as_millis().clamp(1, u32::MAX as u128) as u32;
            match self.transport.read_report(wait_ms)? {
                None => return Err(RainyError::Timeout(label.to_string())),
                Some(buf) => match parse_input_report(&buf) {
                    Ok(parsed) => {
                        if matcher(&parsed) {
                            return Ok(parsed);
                        }
                        let was_active = self.wireless_active;
                        if let Some(ev) = self.handle_unsolicited(&parsed) {
                            debug!("收到异步通知: {ev:?}");
                            if matches!(ev, DeviceEvent::WirelessOnline(false)) {
                                return Err(RainyError::WirelessOffline);
                            }
                            if was_active && matches!(ev, DeviceEvent::WirelessSessionClosed) {
                                return Err(RainyError::Disconnected(
                                    "2.4G 转发会话在传输期间被接收器关闭".into(),
                                ));
                            }
                        } else {
                            debug!("忽略非目标帧: {parsed:?}");
                        }
                    }
                    Err(e) => {
                        debug!("忽略无法解析的输入帧: {e}");
                    }
                },
            }
        }
    }

    /// Check 2.4G wireless online status (`0x65`). Always returns `true` for USB wired.
    pub fn check_wireless_online(&mut self) -> Result<bool> {
        if !self.is_wireless() {
            return Ok(true);
        }
        let timeout = self.control_timeout_ms();
        self.send_frame(&frame_wireless_online(), timeout)?;
        let rep = self.wait_for(timeout, "2.4G 在线检测 (0x65)", |f| {
            matches!(f, ParsedFrame::WirelessOnline { .. })
        })?;
        match rep {
            ParsedFrame::WirelessOnline { online } => {
                self.wireless_online = Some(online);
                Ok(online)
            }
            _ => unreachable!(),
        }
    }

    fn begin_wireless_session(&mut self) -> Result<()> {
        if !self.is_wireless() || self.wireless_active {
            return Ok(());
        }
        if let Some(closed) = self.last_wireless_close {
            let gap = Duration::from_millis(WIRELESS_REOPEN_GAP_MS);
            if closed.elapsed() < gap {
                thread::sleep(gap - closed.elapsed());
            }
            // Re-verify online status if idle > 5s so sleeping keyboard yields WirelessOffline.
            if closed.elapsed() > Duration::from_secs(5) {
                self.wireless_online = None;
            }
        }
        if self.wireless_online != Some(true) && !self.check_wireless_online()? {
            return Err(RainyError::WirelessOffline);
        }
        let timeout = self.control_timeout_ms();
        self.send_frame(&frame_wireless_session_start(), timeout)?;
        if let Err(e) = self.wait_for(timeout, "开启 2.4G 转发会话 (0x93 01)", |f| {
            matches!(f, ParsedFrame::WirelessSession { active: true })
        }) {
            self.wireless_online = None;
            return Err(e);
        }
        self.wireless_active = true;
        Ok(())
    }

    fn end_wireless_session(&mut self) {
        if !self.is_wireless() || !self.wireless_active {
            return;
        }
        let timeout = self.control_timeout_ms().min(300);
        let _ = self.send_frame(&frame_wireless_session_end(), timeout);
        self.wireless_active = false;
        self.last_wireless_close = Some(Instant::now());
        // Briefly drain any prompt 0x93 00 reply so it never leaks into the next transaction.
        let _ = self.transport.read_report(25);
    }

    fn with_wireless_session<T, F>(&mut self, f: F) -> Result<T>
    where
        F: FnOnce(&mut Self) -> Result<T>,
    {
        self.ensure_no_barrier()?;
        let opened_here = self.is_wireless() && !self.wireless_active;
        if opened_here {
            self.begin_wireless_session()?;
        }
        let result = f(self);
        if opened_here {
            self.end_wireless_session();
        }
        result
    }

    fn send_scan_stop(&mut self) -> Result<()> {
        let timeout = self.control_timeout_ms();
        self.send_frame(&frame_scan_stop(), timeout)?;
        self.wait_for(timeout, "暂停键盘扫描 (F7 00)", |f| {
            matches!(f, ParsedFrame::KeyScanAck { resumed: false })
        })?;
        Ok(())
    }

    fn send_scan_resume(&mut self) -> Result<()> {
        let timeout = self.control_timeout_ms();
        self.send_frame(&frame_scan_resume(), timeout)?;
        self.wait_for(timeout, "恢复键盘扫描 (F7 01)", |f| {
            matches!(f, ParsedFrame::KeyScanAck { resumed: true })
        })?;
        Ok(())
    }

    fn with_write_transaction<T, F>(&mut self, f: F) -> Result<T>
    where
        F: FnOnce(&mut Self) -> Result<T>,
    {
        self.with_wireless_session(|this| {
            this.send_scan_stop()?;
            let res = f(this);
            let resume_res = this.send_scan_resume();
            if let Err(ref re) = resume_res {
                this.transport_barrier = Some(format!("恢复扫描 F7 01 失败: {re}"));
            }
            match (res, resume_res) {
                (Ok(val), Ok(())) => Ok(val),
                (Err(e), _) => Err(e),
                (Ok(_), Err(e)) => Err(e),
            }
        })
    }

    /// Read a parameter block (`0xE4`), automatically chunking & retrying on read timeout.
    pub fn read_param(
        &mut self,
        data_id: u8,
        start_offset: u16,
        total_len: usize,
        element_size: usize,
    ) -> Result<Vec<u8>> {
        if (start_offset as usize)
            .checked_add(total_len)
            .is_none_or(|end| end > (u16::MAX as usize) + 1)
        {
            return Err(RainyError::InvalidArgument(format!(
                "读取偏移越界: offset={start_offset}, len={total_len}"
            )));
        }
        self.with_wireless_session(|this| {
            let mut out = Vec::with_capacity(total_len);
            let mut offset = start_offset as usize;
            let mut remaining = total_len;

            while remaining > 0 {
                let chunk = chunk_size_for(remaining, element_size);
                let req = build_read_param_frame(data_id, offset as u16, chunk as u8);
                let req_sum_full = sum16(&req);
                let req_sum_hdr = u16::from_le_bytes([req[7], req[8]]);

                let mut last_err = None;
                let mut got = None;

                for attempt in 0..LOAD_PACKET_RETRIES {
                    if this.is_wireless() && !this.wireless_active {
                        this.begin_wireless_session()?;
                    }
                    if this.is_wireless() {
                        if let Some(prev) = this.last_e4_reply {
                            let gap = Duration::from_millis(WIRELESS_E4_READ_GAP_MS);
                            if prev.elapsed() < gap {
                                thread::sleep(gap - prev.elapsed());
                            }
                        }
                    }

                    let tx_timeout = this.control_timeout_ms();
                    if let Err(e) = this.send_frame(&req, tx_timeout) {
                        last_err = Some(e);
                        break;
                    }

                    let read_timeout = this.e4_timeout_ms();
                    let expected_off = offset as u16;
                    match this.wait_for(
                        read_timeout,
                        &format!("读取参数 0x{data_id:02X}@{expected_off}"),
                        |f| {
                            matches!(
                                f,
                                ParsedFrame::ReadParam { data_id: id, offset: off, data, .. }
                                if *id == data_id && *off == expected_off && data.len() == chunk
                            )
                        },
                    ) {
                        Ok(ParsedFrame::ReadParam {
                            data,
                            checksum_received,
                            checksum_expected,
                            ..
                        }) => {
                            this.last_e4_reply = Some(Instant::now());
                            if checksum_received != checksum_expected {
                                if checksum_received == req_sum_full
                                    || checksum_received == req_sum_hdr
                                {
                                    debug!(
                                        "参数 0x{data_id:02X} 命中固件请求缓冲校验和特性 (0x{checksum_received:04X})"
                                    );
                                } else if matches!(data_id, data_id::IPS_ACK | data_id::IPS_FW_VERSION)
                                {
                                    warn!(
                                        "IPS 参数 0x{data_id:02X} 校验和不匹配 (attempt {}): exp=0x{checksum_expected:04X}, got=0x{checksum_received:04X}",
                                        attempt + 1
                                    );
                                    last_err = Some(RainyError::ChecksumMismatch {
                                        expected: checksum_expected,
                                        actual: checksum_received,
                                    });
                                    if attempt + 1 < LOAD_PACKET_RETRIES {
                                        thread::sleep(Duration::from_millis(40));
                                        this.transport.flush_input();
                                        continue;
                                    }
                                    break;
                                } else {
                                    // Real Rainy75 V2 v0.89 firmware reuses dirty scratch bytes when summing short
                                    // registers (0x45, 0x46, 0x48, 0x4E, 0x83, 0x87); match WOBHub's exact rule:
                                    // accept after strict header/len/data_id/offset/footer verification and log.
                                    debug!(
                                        "参数 0x{data_id:02X} 固件校验和特性偏差: exp=0x{checksum_expected:04X}, got=0x{checksum_received:04X}"
                                    );
                                }
                            }
                            got = Some(data);
                            break;
                        }
                        Ok(_) => unreachable!(),
                        Err(e @ RainyError::Timeout(_)) => {
                            last_err = Some(e);
                            if attempt + 1 < LOAD_PACKET_RETRIES {
                                thread::sleep(Duration::from_millis(40));
                                this.transport.flush_input();
                            }
                        }
                        Err(e) => {
                            last_err = Some(e);
                            break;
                        }
                    }
                }

                match got {
                    Some(bytes) => {
                        out.extend_from_slice(&bytes);
                        offset += chunk;
                        remaining -= chunk;
                    }
                    None => {
                        return Err(last_err.unwrap_or_else(|| {
                            RainyError::Timeout(format!("读取参数 0x{data_id:02X} 失败"))
                        }));
                    }
                }
            }
            Ok(out)
        })
    }

    /// Write a single `0xE3` chunk inside an already-open transaction.
    fn write_param_chunk_raw(
        &mut self,
        data_id: u8,
        offset: u16,
        chunk: &[u8],
        expect_profile_notify: bool,
    ) -> Result<()> {
        let frame = build_write_param_frame(data_id, offset, chunk)?;
        let timeout = self.control_timeout_ms();
        if let Err(e) = self.send_frame(&frame, timeout) {
            if matches!(e, RainyError::Timeout(_)) {
                self.transport_barrier = Some(format!("写入 0x{data_id:02X} sendReport 超时"));
            }
            return Err(e);
        }

        let res = if expect_profile_notify {
            match self.wait_for(timeout, "切换配置确认 (C0)", |f| {
                matches!(
                    f,
                    ParsedFrame::ProfileNotify { .. } | ParsedFrame::WriteAck { .. }
                )
            }) {
                Ok(ParsedFrame::ProfileNotify { profile }) => {
                    if (profile as usize) < PROFILE_COUNT {
                        self.cached_profile = Some(profile);
                        Ok(())
                    } else {
                        Err(RainyError::InvalidFrame(format!(
                            "配置切换返回非法槽位 {profile}"
                        )))
                    }
                }
                Ok(ParsedFrame::WriteAck { status: 0 }) => Ok(()),
                Ok(ParsedFrame::WriteAck { status }) => Err(RainyError::WriteRejected(status)),
                Ok(_) => unreachable!(),
                Err(e) => Err(e),
            }
        } else {
            match self.wait_for(timeout, &format!("写入参数 0x{data_id:02X} ACK"), |f| {
                matches!(f, ParsedFrame::WriteAck { .. })
            }) {
                Ok(ParsedFrame::WriteAck { status: 0 }) => Ok(()),
                Ok(ParsedFrame::WriteAck { status }) => Err(RainyError::WriteRejected(status)),
                Ok(_) => unreachable!(),
                Err(e) => Err(e),
            }
        };

        if let Err(RainyError::Timeout(msg)) = &res {
            self.transport_barrier = Some(format!("写入确认超时：{msg}"));
        }
        res
    }

    fn write_param_chunked_in_tx(
        &mut self,
        data_id: u8,
        start_offset: u16,
        data: &[u8],
        element_size: usize,
        expect_profile_notify: bool,
    ) -> Result<()> {
        if (start_offset as usize)
            .checked_add(data.len())
            .is_none_or(|end| end > (u16::MAX as usize) + 1)
        {
            return Err(RainyError::InvalidArgument(format!(
                "写入偏移越界: offset={start_offset}, len={}",
                data.len()
            )));
        }
        let mut pos = 0usize;
        while pos < data.len() {
            let chunk = chunk_size_for(data.len() - pos, element_size);
            self.write_param_chunk_raw(
                data_id,
                start_offset + pos as u16,
                &data[pos..pos + chunk],
                expect_profile_notify,
            )?;
            pos += chunk;
        }
        Ok(())
    }

    /// Query battery & charging state (`0xBB`).
    pub fn query_battery(&mut self) -> Result<BatteryInfo> {
        self.ensure_no_barrier()?;
        let timeout = self.control_timeout_ms();
        // Try standard query first; works on both USB and 2.4G.
        self.send_frame(&frame_battery_query(), timeout)?;
        let rep = self.wait_for(timeout, "查询电量 (0xBB)", |f| {
            matches!(f, ParsedFrame::Battery { .. })
        })?;
        if let ParsedFrame::Battery {
            percent,
            charge_state,
            extended_voltage_mv,
        } = rep
        {
            let info = BatteryInfo {
                percent,
                charge_state: ChargeState::from_byte(charge_state),
                voltage_mv: extended_voltage_mv,
            };
            self.cached_battery = Some(info);
            Ok(info)
        } else {
            unreachable!()
        }
    }

    /// Try extended 14-byte battery telemetry (`BE BB 05 00 ED`), falling back to standard `0xBB`.
    pub fn query_battery_extended(&mut self) -> Result<BatteryInfo> {
        self.ensure_no_barrier()?;
        let timeout = self.control_timeout_ms().min(500);
        self.send_frame(&frame_battery_extended_query(), timeout)?;
        match self.wait_for(timeout, "查询扩展电量 (0xBB 00)", |f| {
            matches!(f, ParsedFrame::Battery { .. })
        }) {
            Ok(ParsedFrame::Battery {
                percent,
                charge_state,
                extended_voltage_mv,
            }) => {
                let info = BatteryInfo {
                    percent,
                    charge_state: ChargeState::from_byte(charge_state),
                    voltage_mv: extended_voltage_mv,
                };
                self.cached_battery = Some(info);
                Ok(info)
            }
            Ok(_) => unreachable!(),
            Err(RainyError::Timeout(_)) => {
                self.transport.flush_input();
                self.query_battery()
            }
            Err(e) => Err(e),
        }
    }

    /// Query receiver firmware version (`0xD1`, 2.4G Receiver `0x3071` only).
    pub fn query_receiver_version(&mut self) -> Result<Option<[u8; 3]>> {
        if !self.is_wireless() {
            return Ok(None);
        }
        self.ensure_no_barrier()?;
        let timeout = self.control_timeout_ms();
        self.send_frame(&frame_receiver_version(), timeout)?;
        match self.wait_for(timeout, "查询接收器固件版本 (0xD1)", |f| {
            matches!(f, ParsedFrame::ReceiverVersion(_))
        }) {
            Ok(ParsedFrame::ReceiverVersion(ver)) => Ok(Some(ver)),
            _ => Ok(None),
        }
    }

    /// Query main MCU firmware version over USB (`0x1D`, fallback to `0x44`).
    pub fn query_main_version_usb(&mut self) -> Result<Option<[u8; 3]>> {
        if self.is_wireless() {
            return Ok(None);
        }
        self.ensure_no_barrier()?;
        let timeout = 400;
        self.send_frame(&frame_main_version_usb(), timeout)?;
        match self.wait_for(timeout, "查询主控版本 (0x1D)", |f| {
            matches!(f, ParsedFrame::MainVersionUsb(_))
        }) {
            Ok(ParsedFrame::MainVersionUsb(ver)) => Ok(Some(ver)),
            _ => Ok(None),
        }
    }

    /// Read a complete, consistent hardware snapshot of Rainy75 V2.
    pub fn read_snapshot(&mut self) -> Result<DeviceSnapshot> {
        let info = self.info().clone();
        let mut snap = DeviceSnapshot::empty(info.kind, info.product_name.clone());

        // Receiver version (outside wireless forwarding session).
        if self.is_wireless() {
            snap.firmware.receiver_version = self.query_receiver_version().ok().flatten();
        }

        // Battery query (works directly on USB and 2.4G).
        snap.battery = self.query_battery_extended().ok().or(self.cached_battery);

        // Read all registers in a single wireless forwarding session on 2.4G.
        self.with_wireless_session(|this| {
            // 1. Main firmware version & active profile (0x44, 0x45, 0x46)
            let fw_bytes = this.read_param(data_id::MAIN_FW_VERSION, 0, 4, 4)?;
            snap.firmware.main_version = [fw_bytes[0], fw_bytes[1], fw_bytes[2]];
            snap.active_profile = fw_bytes[3].min((PROFILE_COUNT - 1) as u8);

            if let Ok(prof_b) = this.read_param(data_id::ACTIVE_PROFILE, 0, 1, 1) {
                snap.active_profile = prof_b[0].min((PROFILE_COUNT - 1) as u8);
            }
            this.cached_profile = Some(snap.active_profile);

            if let Ok(extra_p) = this.read_param(data_id::EXTRA_PROFILES_ENABLE, 0, 2, 1) {
                snap.extra_profiles_enabled = [extra_p[0] != 0, extra_p[1] != 0];
            }

            // 2. Top-right module & IPS version
            if let Ok(mod_b) = this.read_param(data_id::TOP_RIGHT_MODULE, 0, 1, 1) {
                snap.system.top_right_module = TopRightModule::from_byte(mod_b[0]);
            }
            if snap.system.top_right_module == TopRightModule::IpsScreen {
                if let Ok(ips_b) = this.read_param(data_id::IPS_FW_VERSION, 0, 3, 3) {
                    let ver = u16::from_le_bytes([ips_b[1], ips_b[2]]);
                    if ips_b[0] == 1 && ver != 0 {
                        snap.firmware.ips_version = Some([0, (ver >> 8) as u8, (ver & 0xFF) as u8]);
                    }
                }
            }

            // 3. System settings: polling rate, sleep, debounce, mac/winlock, battery threshold, counters
            if let Ok(pr) = this.read_param(data_id::POLLING_RATE, 0, 1, 1) {
                snap.system.polling_rate = PollingRate::from_byte(pr[0]);
            }
            if let Ok(sl) = this.read_param(data_id::SLEEP_TIMERS, 0, 4, 2) {
                snap.system.light_sleep_secs = u16::from_le_bytes([sl[0], sl[1]]);
                snap.system.deep_sleep_secs = u16::from_le_bytes([sl[2], sl[3]]);
            }
            if let Ok(pd) = this.read_param(data_id::PRESS_DEBOUNCE, 0, KEY_COUNT_PHYSICAL, 1) {
                snap.system.press_debounce = pd;
            }
            if let Ok(rd) = this.read_param(data_id::RELEASE_DEBOUNCE, 0, KEY_COUNT_PHYSICAL, 1) {
                snap.system.release_debounce = rd;
            }
            if let Ok(mw) = this.read_param(data_id::MAC_AND_WINLOCK, 0, 2, 1) {
                snap.system.mac_mode = mw[0] != 0;
                snap.system.win_locked = mw[1] != 0;
            }
            if let Ok(lb) = this.read_param(data_id::LOW_BATTERY_THRESHOLD, 0, 1, 1) {
                snap.system.low_battery_threshold = lb[0];
            }
            if let Ok(kp) = this.read_param(data_id::TOTAL_KEY_PRESSES, 0, 8, 8) {
                snap.system.total_key_presses = u64::from_le_bytes(kp[..8].try_into().unwrap());
            }
            if let Ok(rt) = this.read_param(data_id::TOTAL_RUNTIME_SECS, 0, 8, 8) {
                snap.system.total_runtime_secs = u64::from_le_bytes(rt[..8].try_into().unwrap());
            }

            // 4. Keymap layers 0..5 (each 84 x i16 LE = 168 bytes)
            for (layer, layer_slot) in snap.keymap.iter_mut().enumerate().take(LAYER_COUNT) {
                let raw = this.read_param(
                    data_id::keymap_layer(layer as u8),
                    0,
                    KEY_COUNT_TOTAL * 2,
                    2,
                )?;
                let mut codes = Vec::with_capacity(KEY_COUNT_TOTAL);
                for chunk in raw.as_chunks::<2>().0 {
                    codes.push(i16::from_le_bytes(*chunk));
                }
                *layer_slot = codes;
            }

            // 5. Advanced keys (40 x 12B = 480B)
            let adv_raw = this.read_param(
                data_id::ADVANCED_KEY_RECORDS,
                0,
                ADVANCED_KEY_SLOTS * 12,
                12,
            )?;
            snap.advanced_keys = adv_raw
                .as_chunks::<12>()
                .0
                .iter()
                .map(|c| AdvancedKeyRecord::from_bytes(c))
                .collect();

            // 6. Macro bindings (40 x 8B = 320B)
            let mb_raw = this.read_param(
                data_id::MACRO_BINDING_RECORDS,
                0,
                MACRO_BINDING_SLOTS * 8,
                8,
            )?;
            snap.macro_bindings = mb_raw
                .as_chunks::<8>()
                .0
                .iter()
                .map(|c| MacroBinding::from_bytes(c))
                .collect();

            // 7. Global macros (0x50, 0x51, 0x52, and only used slices of 0x53!)
            let m_enabled = this.read_param(data_id::MACRO_ENABLED, 0, MACRO_SLOTS, 1)?;
            let m_counts_raw =
                this.read_param(data_id::MACRO_ACTION_COUNTS, 0, MACRO_SLOTS * 2, 2)?;
            let m_offsets_raw =
                this.read_param(data_id::MACRO_BYTE_OFFSETS, 0, MACRO_SLOTS * 2, 2)?;

            for i in 0..MACRO_SLOTS {
                let enabled = m_enabled[i] != 0;
                let count =
                    u16::from_le_bytes([m_counts_raw[i * 2], m_counts_raw[i * 2 + 1]]) as usize;
                let byte_off =
                    u16::from_le_bytes([m_offsets_raw[i * 2], m_offsets_raw[i * 2 + 1]]) as usize;
                let byte_len = count.saturating_mul(MACRO_ACTION_BYTES);

                let mut actions = Vec::new();
                if count > 0 && byte_off + byte_len <= MACRO_POOL_BYTES {
                    let action_bytes = this.read_param(
                        data_id::MACRO_ACTION_POOL,
                        byte_off as u16,
                        byte_len,
                        MACRO_ACTION_BYTES,
                    )?;
                    actions = action_bytes
                        .as_chunks::<MACRO_ACTION_BYTES>()
                        .0
                        .iter()
                        .map(|c| MacroAction::from_bytes(c))
                        .collect();
                }
                snap.macros[i] = MacroSlot { enabled, actions };
            }

            // 8. Key lighting (0x32, 0x30, 0x31)
            let fx_raw = this.read_param(data_id::KEY_BACKLIGHT_EFFECT, 0, 8, 8)?;
            snap.key_lighting = LightingConfig::from_bytes(&fx_raw);

            let rgb_raw = this.read_param(data_id::KEY_CUSTOM_RGB, 0, LED_COUNT_KEYS * 3, 3)?;
            snap.key_custom_rgb = rgb_raw.as_chunks::<3>().0.to_vec();

            let static_raw = this.read_param(data_id::KEY_STATIC_FLAGS, 0, LED_COUNT_KEYS, 1)?;
            snap.key_static_flags = static_raw.into_iter().map(|b| b != 0).collect();

            // 9. Optional 7x7 LED Matrix module (0x38, 0x36, 0x37)
            if snap.system.top_right_module == TopRightModule::LedMatrix7x7 {
                if let Ok(mfx) = this.read_param(data_id::MATRIX_EFFECT, 0, 8, 8) {
                    snap.matrix_lighting = LightingConfig::from_bytes(&mfx);
                }
                if let Ok(mrgb) =
                    this.read_param(data_id::MATRIX_CUSTOM_RGB, 0, MATRIX_LED_COUNT * 3, 3)
                {
                    snap.matrix_custom_rgb = mrgb.as_chunks::<3>().0.to_vec();
                }
                if let Ok(mfl) =
                    this.read_param(data_id::MATRIX_STATIC_FLAGS, 0, MATRIX_LED_COUNT, 1)
                {
                    snap.matrix_static_flags = mfl.into_iter().map(|b| b != 0).collect();
                }
            }

            Ok(())
        })?;

        Ok(snap)
    }

    // ==================== KEYMAP ====================

    pub fn set_key(
        &mut self,
        layer: u8,
        key_index: usize,
        keycode: i16,
        main_fw_rev: u32,
        mac_mode: bool,
    ) -> Result<()> {
        if layer as usize >= LAYER_COUNT || key_index >= KEY_COUNT_TOTAL {
            return Err(RainyError::InvalidArgument("层号或键位索引越界".into()));
        }
        if is_firmware_reserved(layer, key_index, main_fw_rev) {
            return Err(RainyError::InvalidArgument(
                "该键位为当前固件保留位，禁止覆盖映射".into(),
            ));
        }
        let factory_def = crate::layout::default_keycode(layer, key_index, mac_mode);
        if keycode != factory_def && !is_valid_keymap_output(keycode) {
            return Err(RainyError::InvalidArgument(format!(
                "不支持作为普通键位输出的键码：{keycode}"
            )));
        }
        let bytes = keycode.to_le_bytes();
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(
                data_id::keymap_layer(layer),
                (key_index * 2) as u16,
                &bytes,
                2,
                false,
            )
        })
    }

    pub fn restore_layer_defaults(
        &mut self,
        layer: u8,
        mac_mode: bool,
        main_fw_rev: u32,
    ) -> Result<Vec<i16>> {
        if layer as usize >= LAYER_COUNT {
            return Err(RainyError::InvalidArgument("层号越界".into()));
        }
        let defaults = default_layer_keycodes(layer, mac_mode);
        self.with_write_transaction(|this| {
            // Write only non-reserved keys (or write whole non-reserved spans) so firmware stays happy.
            let mut idx = 0usize;
            while idx < KEY_COUNT_TOTAL {
                if is_firmware_reserved(layer, idx, main_fw_rev) {
                    idx += 1;
                    continue;
                }
                let start = idx;
                let mut payload = Vec::new();
                while idx < KEY_COUNT_TOTAL && !is_firmware_reserved(layer, idx, main_fw_rev) {
                    payload.extend_from_slice(&defaults[idx].to_le_bytes());
                    idx += 1;
                }
                this.write_param_chunked_in_tx(
                    data_id::keymap_layer(layer),
                    (start * 2) as u16,
                    &payload,
                    2,
                    false,
                )?;
            }
            Ok(())
        })?;
        Ok(defaults)
    }

    // ==================== ADVANCED KEYS ====================

    pub fn set_advanced_key(&mut self, slot: usize, record: AdvancedKeyRecord) -> Result<()> {
        if slot == 0 || slot >= ADVANCED_KEY_SLOTS {
            return Err(RainyError::InvalidArgument(
                "高级键槽位必须在 1..=39（槽位 0 为固件旋钮长按保留）".into(),
            ));
        }
        match record {
            AdvancedKeyRecord::Disabled => {}
            AdvancedKeyRecord::ModTap {
                layer,
                key1,
                output_keycode,
                ..
            } => {
                if layer as usize >= LAYER_COUNT || key1 as usize >= KEY_COUNT_TOTAL {
                    return Err(RainyError::InvalidArgument("层号或按键索引无效".into()));
                }
                if !is_valid_advanced_output(output_keycode, false) {
                    return Err(RainyError::InvalidArgument("MT 输出键码不支持".into()));
                }
            }
            AdvancedKeyRecord::ToggleHold {
                layer,
                key1,
                output_keycode,
                ..
            } => {
                if layer as usize >= LAYER_COUNT || key1 as usize >= KEY_COUNT_TOTAL {
                    return Err(RainyError::InvalidArgument("层号或按键索引无效".into()));
                }
                if !is_valid_advanced_output(output_keycode, true) {
                    return Err(RainyError::InvalidArgument("TGL 输出键码不支持".into()));
                }
            }
            AdvancedKeyRecord::Socd {
                layer, key1, key2, ..
            } => {
                if layer as usize >= LAYER_COUNT
                    || key1 as usize >= KEY_COUNT_TOTAL
                    || key2 as usize >= KEY_COUNT_TOTAL
                    || key1 == key2
                {
                    return Err(RainyError::InvalidArgument(
                        "SOCD 需要两个不同的有效按键".into(),
                    ));
                }
            }
            AdvancedKeyRecord::KeyOverride {
                layer,
                key1,
                output_keycode,
                ..
            } => {
                if layer as usize >= LAYER_COUNT || key1 as usize >= KEY_COUNT_TOTAL {
                    return Err(RainyError::InvalidArgument("层号或按键索引无效".into()));
                }
                if !is_valid_advanced_output(output_keycode, false) {
                    return Err(RainyError::InvalidArgument("覆写输出键码不支持".into()));
                }
            }
        }
        let bytes = record.to_bytes();
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(
                data_id::ADVANCED_KEY_RECORDS,
                (slot * 12) as u16,
                &bytes,
                12,
                false,
            )
        })
    }

    // ==================== LIGHTING ====================

    pub fn set_key_lighting(&mut self, cfg: LightingConfig) -> Result<()> {
        let bytes = cfg.to_bytes();
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(data_id::KEY_BACKLIGHT_EFFECT, 0, &bytes, 8, false)
        })
    }

    pub fn set_per_key_rgb(
        &mut self,
        key_indices: &[usize],
        rgb: [u8; 3],
        static_enabled: bool,
    ) -> Result<()> {
        let mut led_indices = Vec::new();
        for &ki in key_indices {
            if let Some(li) = key_index_to_light_index(ki) {
                if !led_indices.contains(&li) {
                    led_indices.push(li);
                }
                if li == CAPS_LIGHT_INDEX && !led_indices.contains(&CAPS_INDICATOR_LIGHT_INDEX) {
                    led_indices.push(CAPS_INDICATOR_LIGHT_INDEX);
                }
            }
        }
        if led_indices.is_empty() {
            return Ok(());
        }
        // Sort & coalesce contiguous LED runs so "Select All" writes in 3 packets instead of 164!
        led_indices.sort_unstable();
        led_indices.dedup();
        let flag_byte = if static_enabled { 1u8 } else { 0u8 };

        self.with_write_transaction(|this| {
            let mut i = 0;
            while i < led_indices.len() {
                let start_led = led_indices[i];
                let mut end_led = start_led;
                while i + 1 < led_indices.len() && led_indices[i + 1] == end_led + 1 {
                    i += 1;
                    end_led = led_indices[i];
                }
                let run_len = end_led - start_led + 1;
                if static_enabled {
                    let mut rgb_run = Vec::with_capacity(run_len * 3);
                    for _ in 0..run_len {
                        rgb_run.extend_from_slice(&rgb);
                    }
                    this.write_param_chunked_in_tx(
                        data_id::KEY_CUSTOM_RGB,
                        (start_led * 3) as u16,
                        &rgb_run,
                        3,
                        false,
                    )?;
                }
                let flags_run = vec![flag_byte; run_len];
                this.write_param_chunked_in_tx(
                    data_id::KEY_STATIC_FLAGS,
                    start_led as u16,
                    &flags_run,
                    1,
                    false,
                )?;
                i += 1;
            }
            Ok(())
        })
    }

    pub fn clear_all_per_key_static(&mut self) -> Result<()> {
        let zeros = vec![0u8; LED_COUNT_KEYS];
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(data_id::KEY_STATIC_FLAGS, 0, &zeros, 1, false)
        })
    }

    pub fn set_matrix_lighting(&mut self, cfg: LightingConfig) -> Result<()> {
        let bytes = cfg.to_bytes();
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(data_id::MATRIX_EFFECT, 0, &bytes, 8, false)
        })
    }

    pub fn set_matrix_pixel_rgb(
        &mut self,
        pixel_index: usize,
        rgb: [u8; 3],
        static_enabled: bool,
    ) -> Result<()> {
        if pixel_index >= MATRIX_LED_COUNT {
            return Err(RainyError::InvalidArgument("点阵像素索引越界".into()));
        }
        self.with_write_transaction(|this| {
            if static_enabled {
                this.write_param_chunked_in_tx(
                    data_id::MATRIX_CUSTOM_RGB,
                    (pixel_index * 3) as u16,
                    &rgb,
                    3,
                    false,
                )?;
            }
            this.write_param_chunked_in_tx(
                data_id::MATRIX_STATIC_FLAGS,
                pixel_index as u16,
                &[if static_enabled { 1 } else { 0 }],
                1,
                false,
            )
        })
    }

    pub fn clear_all_matrix_static(&mut self) -> Result<()> {
        let zeros = vec![0u8; MATRIX_LED_COUNT];
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(data_id::MATRIX_STATIC_FLAGS, 0, &zeros, 1, false)
        })
    }

    /// Read live realtime RGB565 LED buffer (`0x3F`) for live UI lighting preview.
    pub fn read_realtime_rgb(&mut self) -> Result<Vec<[u8; 3]>> {
        let raw = self.read_param(data_id::REALTIME_RGB565, 0, LED_COUNT_KEYS * 2, 2)?;
        Ok(raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| rgb565_to_rgb888(u16::from_le_bytes(*c)))
            .collect())
    }

    /// Stream one live RGB888 frame (converted to RGB565, USB `0x0C` send-only).
    pub fn stream_realtime_rgb_usb(&mut self, leds: &[[u8; 3]]) -> Result<()> {
        self.ensure_no_barrier()?;
        if self.is_wireless() {
            return Err(RainyError::UsbOnly);
        }
        let mut buf = [0u8; LED_COUNT_KEYS * 2];
        for i in 0..LED_COUNT_KEYS {
            let src = if i == CAPS_INDICATOR_LIGHT_INDEX {
                leds.get(CAPS_LIGHT_INDEX).copied().unwrap_or([0, 0, 0])
            } else {
                leds.get(i).copied().unwrap_or([0, 0, 0])
            };
            let packed = rgb888_to_rgb565(src[0], src[1], src[2]).to_le_bytes();
            buf[i * 2] = packed[0];
            buf[i * 2 + 1] = packed[1];
        }
        let frame = build_realtime_rgb_usb_frame(&buf);
        self.send_frame(&frame, 200)
    }

    // ==================== MACROS ====================

    /// Save all 20 global macro slots using RainyRT's safe write ordering:
    /// disable (0x50=0) -> write action pool (0x53) -> offsets (0x52) -> counts (0x51) -> enable (0x50).
    pub fn save_macros(&mut self, macros: &[MacroSlot]) -> Result<()> {
        if macros.len() != MACRO_SLOTS {
            return Err(RainyError::InvalidArgument(format!(
                "宏列表长度必须为 {MACRO_SLOTS}"
            )));
        }
        let total_actions: usize = macros.iter().map(|m| m.actions.len()).sum();
        if total_actions > MACRO_MAX_ACTIONS {
            return Err(RainyError::InvalidArgument(format!(
                "宏动作总数 {total_actions} 超出硬件上限 {MACRO_MAX_ACTIONS}"
            )));
        }

        let mut pool = Vec::with_capacity(total_actions * MACRO_ACTION_BYTES);
        let mut offsets = [0u8; MACRO_SLOTS * 2];
        let mut counts = [0u8; MACRO_SLOTS * 2];
        let mut enabled = [0u8; MACRO_SLOTS];

        for (i, slot) in macros.iter().enumerate() {
            for a in &slot.actions {
                if !is_basic_output(a.keycode) {
                    return Err(RainyError::InvalidArgument(format!(
                        "宏 {} 包含不支持的动作键码 {}",
                        i + 1,
                        a.keycode
                    )));
                }
            }
            let off = pool.len() as u16;
            let cnt = slot.actions.len() as u16;
            offsets[i * 2..i * 2 + 2].copy_from_slice(&off.to_le_bytes());
            counts[i * 2..i * 2 + 2].copy_from_slice(&cnt.to_le_bytes());
            enabled[i] = if slot.enabled && cnt > 0 { 1 } else { 0 };
            for a in &slot.actions {
                pool.extend_from_slice(&a.to_bytes());
            }
        }

        let disable_all = [0u8; MACRO_SLOTS];
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(data_id::MACRO_ENABLED, 0, &disable_all, 1, false)?;
            if !pool.is_empty() {
                this.write_param_chunked_in_tx(
                    data_id::MACRO_ACTION_POOL,
                    0,
                    &pool,
                    MACRO_ACTION_BYTES,
                    false,
                )?;
            }
            this.write_param_chunked_in_tx(data_id::MACRO_BYTE_OFFSETS, 0, &offsets, 2, false)?;
            this.write_param_chunked_in_tx(data_id::MACRO_ACTION_COUNTS, 0, &counts, 2, false)?;
            this.write_param_chunked_in_tx(data_id::MACRO_ENABLED, 0, &enabled, 1, false)?;
            Ok(())
        })
    }

    pub fn set_macro_binding(&mut self, slot: usize, binding: MacroBinding) -> Result<()> {
        if slot >= MACRO_BINDING_SLOTS {
            return Err(RainyError::InvalidArgument("宏绑定槽位越界".into()));
        }
        if binding.key as usize >= KEY_COUNT_TOTAL
            || binding.layer as usize >= LAYER_COUNT
            || binding.macro_index as usize >= MACRO_SLOTS
        {
            return Err(RainyError::InvalidArgument("宏绑定参数越界".into()));
        }
        if is_firmware_reserved(binding.layer, binding.key as usize, u32::MAX) {
            return Err(RainyError::InvalidArgument(
                "该键位为固件保留位，禁止绑定宏".into(),
            ));
        }
        let rec_bytes = binding.to_bytes();
        let macro_keycode = (KEYCODE_MACRO_BASE + binding.macro_index as i16).to_le_bytes();
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(
                data_id::MACRO_BINDING_RECORDS,
                (slot * 8) as u16,
                &rec_bytes,
                8,
                false,
            )?;
            this.write_param_chunked_in_tx(
                data_id::keymap_layer(binding.layer),
                (binding.key as u16) * 2,
                &macro_keycode,
                2,
                false,
            )
        })
    }

    pub fn clear_macro_binding(&mut self, slot: usize) -> Result<()> {
        if slot >= MACRO_BINDING_SLOTS {
            return Err(RainyError::InvalidArgument("宏绑定槽位越界".into()));
        }
        self.with_write_transaction(|this| {
            // Writing 0xFF to 0x0A[slot] clears the binding & resets linked keymap cell to 1000.
            this.write_param_chunked_in_tx(
                data_id::MACRO_BINDING_KEYS,
                slot as u16,
                &[0xFF],
                1,
                false,
            )
        })
    }

    // ==================== PROFILES ====================

    pub fn switch_profile(&mut self, profile: u8) -> Result<()> {
        if profile as usize >= PROFILE_COUNT {
            return Err(RainyError::InvalidArgument("配置槽位必须在 0..=3".into()));
        }
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(data_id::ACTIVE_PROFILE, 0, &[profile], 1, true)
        })
    }

    pub fn set_extra_profiles_enabled(&mut self, p2: bool, p3: bool) -> Result<()> {
        let bytes = [if p2 { 1 } else { 0 }, if p3 { 1 } else { 0 }];
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(data_id::EXTRA_PROFILES_ENABLE, 0, &bytes, 1, false)
        })
    }

    // ==================== SYSTEM SETTINGS ====================

    pub fn set_polling_rate(&mut self, rate: PollingRate) -> Result<()> {
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(data_id::POLLING_RATE, 0, &[rate as u8], 1, false)
        })
    }

    pub fn set_sleep_timers(&mut self, light_secs: u16, deep_secs: u16) -> Result<()> {
        if light_secs > 0 && deep_secs > 0 && light_secs > deep_secs {
            return Err(RainyError::InvalidArgument(
                "浅休眠时间不能大于深休眠时间".into(),
            ));
        }
        let mut bytes = [0u8; 4];
        bytes[0..2].copy_from_slice(&light_secs.to_le_bytes());
        bytes[2..4].copy_from_slice(&deep_secs.to_le_bytes());
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(data_id::SLEEP_TIMERS, 0, &bytes, 2, false)
        })
    }

    pub fn set_debounce_all(&mut self, press_ms: u8, release_ms: u8) -> Result<()> {
        let press = vec![press_ms; KEY_COUNT_PHYSICAL];
        let release = vec![release_ms; KEY_COUNT_PHYSICAL];
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(data_id::PRESS_DEBOUNCE, 0, &press, 1, false)?;
            this.write_param_chunked_in_tx(data_id::RELEASE_DEBOUNCE, 0, &release, 1, false)
        })
    }

    /// Write independent press/release debounce (ms) for a single physical key (`0..81`).
    pub fn set_debounce_key(
        &mut self,
        key_index: usize,
        press_ms: u8,
        release_ms: u8,
    ) -> Result<()> {
        if key_index >= KEY_COUNT_PHYSICAL {
            return Err(RainyError::InvalidArgument(format!(
                "按键索引 {key_index} 超出物理键范围（0..{}）",
                KEY_COUNT_PHYSICAL
            )));
        }
        self.with_write_transaction(|this| {
            this.write_param_chunked_in_tx(
                data_id::PRESS_DEBOUNCE,
                key_index as u16,
                &[press_ms],
                1,
                false,
            )?;
            this.write_param_chunked_in_tx(
                data_id::RELEASE_DEBOUNCE,
                key_index as u16,
                &[release_ms],
                1,
                false,
            )
        })
    }

    /// Write Mac mode & Win lock (`0x87`). Per WOBHub rules, NEVER wrap `0x87` in `F7 00/01`.
    /// Changing `mac_mode` triggers a keyboard reboot ~100 ms after ACK.
    pub fn set_mac_and_winlock(
        &mut self,
        mac_mode: bool,
        win_locked: bool,
        mac_changed: bool,
    ) -> Result<()> {
        let bytes = [if mac_mode { 1 } else { 0 }, if win_locked { 1 } else { 0 }];
        self.with_wireless_session(|this| {
            this.write_param_chunked_in_tx(data_id::MAC_AND_WINLOCK, 0, &bytes, 1, false)
        })?;
        thread::sleep(Duration::from_millis(if mac_changed { 400 } else { 300 }));
        if mac_changed {
            self.transport_barrier = Some("切换 Mac/Win 模式会触发键盘重启，请重新连接".into());
        }
        Ok(())
    }

    /// Factory reset (`BE DF 04 ED`). Reboots keyboard immediately after ACK.
    pub fn factory_reset(&mut self) -> Result<()> {
        self.with_wireless_session(|this| {
            let timeout = this.control_timeout_ms();
            this.send_frame(&frame_factory_reset(), timeout)?;
            this.wait_for(timeout, "恢复出厂设置 (0xDF)", |f| {
                matches!(f, ParsedFrame::FactoryResetAck)
            })?;
            Ok(())
        })?;
        self.transport_barrier = Some("键盘正在恢复出厂设置并重启，请稍后重新连接".into());
        Ok(())
    }

    // ==================== IMPORT / EXPORT ====================

    pub fn export_profile_json(snap: &DeviceSnapshot) -> Result<String> {
        let exported = ExportedProfile {
            schema_version: 1,
            device: "WOB Rainy75 V2".to_string(),
            keymap: snap.keymap.clone(),
            advanced_keys: snap.advanced_keys.clone(),
            macro_bindings: snap.macro_bindings.clone(),
            key_lighting: snap.key_lighting,
            key_custom_rgb: snap.key_custom_rgb.clone(),
            key_static_flags: snap.key_static_flags.clone(),
        };
        Ok(serde_json::to_string_pretty(&exported)?)
    }

    pub fn validate_exported_profile(imported: &ExportedProfile, main_fw_rev: u32) -> Result<()> {
        if imported.schema_version != 1 {
            return Err(RainyError::InvalidArgument(format!(
                "不支持的配置版本：v{}",
                imported.schema_version
            )));
        }
        if imported.keymap.len() != LAYER_COUNT {
            return Err(RainyError::InvalidArgument("配置 JSON 层数必须为 6".into()));
        }
        for (layer, keys) in imported.keymap.iter().enumerate() {
            if keys.len() != KEY_COUNT_TOTAL {
                return Err(RainyError::InvalidArgument(format!(
                    "Layer {layer} 键位数量必须为 {KEY_COUNT_TOTAL}"
                )));
            }
            for (idx, &code) in keys.iter().enumerate() {
                if is_firmware_reserved(layer as u8, idx, main_fw_rev) {
                    continue;
                }
                let is_macro_code =
                    (KEYCODE_MACRO_BASE..KEYCODE_MACRO_BASE + MACRO_SLOTS as i16).contains(&code);
                if !is_valid_keymap_output(code) && !is_macro_code {
                    return Err(RainyError::InvalidArgument(format!(
                        "Layer {layer} 键 #{idx} 包含无效键码 {code}"
                    )));
                }
            }
        }
        if imported.advanced_keys.len() != ADVANCED_KEY_SLOTS {
            return Err(RainyError::InvalidArgument(format!(
                "高级键数组长度必须为 {ADVANCED_KEY_SLOTS}"
            )));
        }
        for (slot, &rec) in imported.advanced_keys.iter().enumerate().skip(1) {
            validate_advanced_key_record(rec, slot)?;
        }
        if imported.macro_bindings.len() != MACRO_BINDING_SLOTS {
            return Err(RainyError::InvalidArgument(format!(
                "宏绑定数组长度必须为 {MACRO_BINDING_SLOTS}"
            )));
        }
        for (slot, &binding) in imported.macro_bindings.iter().enumerate() {
            if binding.key == 0xFF {
                continue;
            }
            if binding.key as usize >= KEY_COUNT_TOTAL
                || binding.layer as usize >= LAYER_COUNT
                || binding.macro_index as usize >= MACRO_SLOTS
            {
                return Err(RainyError::InvalidArgument(format!(
                    "宏绑定槽位 #{slot} 参数越界"
                )));
            }
            if is_firmware_reserved(binding.layer, binding.key as usize, main_fw_rev) {
                return Err(RainyError::InvalidArgument(format!(
                    "宏绑定槽位 #{slot} 目标键位为当前固件保留位"
                )));
            }
        }
        if !(1..=34).contains(&imported.key_lighting.mode) {
            return Err(RainyError::InvalidArgument(format!(
                "灯效模式 ID {} 超出范围 (1..=34)",
                imported.key_lighting.mode
            )));
        }
        if imported.key_custom_rgb.len() != LED_COUNT_KEYS {
            return Err(RainyError::InvalidArgument(format!(
                "单键 RGB 长度必须为 {LED_COUNT_KEYS}"
            )));
        }
        if imported.key_static_flags.len() != LED_COUNT_KEYS {
            return Err(RainyError::InvalidArgument(format!(
                "单键静态开关长度必须为 {LED_COUNT_KEYS}"
            )));
        }
        Ok(())
    }

    pub fn import_profile_json(&mut self, json: &str, main_fw_rev: u32) -> Result<()> {
        let imported: ExportedProfile = serde_json::from_str(json)?;
        // Strict full validation BEFORE opening any write transaction to prevent partial flash corruption!
        Self::validate_exported_profile(&imported, main_fw_rev)?;

        self.with_write_transaction(|this| {
            for (layer, keys) in imported.keymap.iter().enumerate() {
                let mut idx = 0;
                while idx < KEY_COUNT_TOTAL {
                    if is_firmware_reserved(layer as u8, idx, main_fw_rev) {
                        idx += 1;
                        continue;
                    }
                    let start = idx;
                    let mut payload = Vec::new();
                    while idx < KEY_COUNT_TOTAL
                        && !is_firmware_reserved(layer as u8, idx, main_fw_rev)
                    {
                        payload.extend_from_slice(&keys[idx].to_le_bytes());
                        idx += 1;
                    }
                    this.write_param_chunked_in_tx(
                        data_id::keymap_layer(layer as u8),
                        (start * 2) as u16,
                        &payload,
                        2,
                        false,
                    )?;
                }
            }

            // Write user advanced keys (slots 1..=39; preserve slot 0 firmware knob hold).
            let mut adv_bytes = Vec::with_capacity((ADVANCED_KEY_SLOTS - 1) * 12);
            for &rec in imported.advanced_keys.iter().skip(1) {
                adv_bytes.extend_from_slice(&rec.to_bytes());
            }
            this.write_param_chunked_in_tx(
                data_id::ADVANCED_KEY_RECORDS,
                12,
                &adv_bytes,
                12,
                false,
            )?;

            // Write macro bindings (40 x 8B)
            let mut mb_bytes = Vec::with_capacity(MACRO_BINDING_SLOTS * 8);
            for &b in &imported.macro_bindings {
                let sanitized = if b.is_empty() {
                    MacroBinding::default()
                } else {
                    b
                };
                mb_bytes.extend_from_slice(&sanitized.to_bytes());
            }
            this.write_param_chunked_in_tx(data_id::MACRO_BINDING_RECORDS, 0, &mb_bytes, 8, false)?;

            // Write lighting config & per-key static RGB
            let fx = imported.key_lighting.to_bytes();
            this.write_param_chunked_in_tx(data_id::KEY_BACKLIGHT_EFFECT, 0, &fx, 8, false)?;
            let mut rgb_flat = Vec::with_capacity(LED_COUNT_KEYS * 3);
            for c in &imported.key_custom_rgb {
                rgb_flat.extend_from_slice(c);
            }
            this.write_param_chunked_in_tx(data_id::KEY_CUSTOM_RGB, 0, &rgb_flat, 3, false)?;
            let flags: Vec<u8> = imported
                .key_static_flags
                .iter()
                .map(|&b| if b { 1 } else { 0 })
                .collect();
            this.write_param_chunked_in_tx(data_id::KEY_STATIC_FLAGS, 0, &flags, 1, false)?;
            Ok(())
        })
    }
}

impl Drop for Rainy75Client {
    fn drop(&mut self) {
        self.end_wireless_session();
    }
}

/// Validate an advanced key record before writing to flash.
pub fn validate_advanced_key_record(record: AdvancedKeyRecord, slot: usize) -> Result<()> {
    if slot == 0 || slot >= ADVANCED_KEY_SLOTS {
        return Err(RainyError::InvalidArgument(
            "高级键槽位必须在 1..=39（槽位 0 为固件旋钮长按保留）".into(),
        ));
    }
    match record {
        AdvancedKeyRecord::Disabled => Ok(()),
        AdvancedKeyRecord::ModTap {
            layer,
            key1,
            output_keycode,
            ..
        } => {
            if layer as usize >= LAYER_COUNT || key1 as usize >= KEY_COUNT_TOTAL {
                return Err(RainyError::InvalidArgument("层号或按键索引无效".into()));
            }
            if !is_valid_advanced_output(output_keycode, false) {
                return Err(RainyError::InvalidArgument("MT 输出键码不支持".into()));
            }
            Ok(())
        }
        AdvancedKeyRecord::ToggleHold {
            layer,
            key1,
            output_keycode,
            ..
        } => {
            if layer as usize >= LAYER_COUNT || key1 as usize >= KEY_COUNT_TOTAL {
                return Err(RainyError::InvalidArgument("层号或按键索引无效".into()));
            }
            if !is_valid_advanced_output(output_keycode, true) {
                return Err(RainyError::InvalidArgument("TGL 输出键码不支持".into()));
            }
            Ok(())
        }
        AdvancedKeyRecord::Socd {
            layer, key1, key2, ..
        } => {
            if layer as usize >= LAYER_COUNT
                || key1 as usize >= KEY_COUNT_TOTAL
                || key2 as usize >= KEY_COUNT_TOTAL
                || key1 == key2
            {
                return Err(RainyError::InvalidArgument(
                    "SOCD 需要两个不同的有效按键".into(),
                ));
            }
            Ok(())
        }
        AdvancedKeyRecord::KeyOverride {
            layer,
            key1,
            output_keycode,
            ..
        } => {
            if layer as usize >= LAYER_COUNT || key1 as usize >= KEY_COUNT_TOTAL {
                return Err(RainyError::InvalidArgument("层号或按键索引无效".into()));
            }
            if !is_valid_advanced_output(output_keycode, false) {
                return Err(RainyError::InvalidArgument("覆写输出键码不支持".into()));
            }
            Ok(())
        }
    }
}

/// Summary helper for system settings debounce display.
pub fn summarize_debounce(values: &[u8]) -> (u8, u8, bool) {
    if values.is_empty() {
        return (0, 0, true);
    }
    let min = *values.iter().min().unwrap_or(&0);
    let max = *values.iter().max().unwrap_or(&0);
    (min, max, min == max)
}

pub fn format_system_summary(sys: &SystemSettings, fw: &FirmwareInfo) -> String {
    let (p_min, p_max, p_uni) = summarize_debounce(&sys.press_debounce);
    let (r_min, r_max, r_uni) = summarize_debounce(&sys.release_debounce);
    let p_str = if p_uni {
        format!("{p_min} ms")
    } else {
        format!("{p_min}..{p_max} ms")
    };
    let r_str = if r_uni {
        format!("{r_min} ms")
    } else {
        format!("{r_min}..{r_max} ms")
    };
    format!(
        "主控 {} | 回报率 {} | 浅/深休眠 {}s/{}s | 防抖(按/抬) {}/{} | Mac:{} Win锁:{} | 模块:{}",
        fw.main_version_string(),
        sys.polling_rate.label(),
        sys.light_sleep_secs,
        sys.deep_sleep_secs,
        p_str,
        r_str,
        if sys.mac_mode { "开" } else { "关" },
        if sys.win_locked { "开" } else { "关" },
        sys.top_right_module.label_zh()
    )
}
