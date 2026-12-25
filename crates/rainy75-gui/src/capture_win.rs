//! Windows native WASAPI Loopback audio capture & GDI desktop color sampler.
//! Zero external crate bloat — uses pure `windows-sys` with strict RAII cleanup.

use rainy75_core::{SCREEN_GRID_H, SCREEN_GRID_LEN, SCREEN_GRID_W};

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::mem::{size_of, zeroed};
    use std::ptr::{self, null, null_mut};

    use windows_sys::core::{GUID, HRESULT};
    use windows_sys::Win32::Graphics::Gdi::{
        CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
        ReleaseDC, SelectObject, SetStretchBltMode, StretchBlt, BITMAPINFO, BITMAPINFOHEADER,
        BI_RGB, DIB_RGB_COLORS, HALFTONE, HBITMAP, HDC, HGDIOBJ, SRCCOPY,
    };
    use windows_sys::Win32::Media::Audio::{
        eConsole, eRender, MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT,
        AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
        WAVE_FORMAT_PCM,
    };
    use windows_sys::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

    use super::{SCREEN_GRID_H, SCREEN_GRID_LEN, SCREEN_GRID_W};

    // Standard Windows SDK IIDs verified against mmdeviceapi.h / audioclient.h.
    const IID_IMM_DEVICE_ENUMERATOR: GUID = GUID::from_u128(0xa95664d2_9614_4f35_a746_de8db63617e6);
    const IID_IAUDIO_CLIENT: GUID = GUID::from_u128(0x1cb9ad4c_dbfa_4c32_b178_c2f568a703b2);
    const IID_IAUDIO_CAPTURE_CLIENT: GUID = GUID::from_u128(0xc8adbd64_e71e_48a0_a4de_185c395cd317);

    const KSDATAFORMAT_SUBTYPE_PCM: GUID = GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);
    const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: GUID =
        GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);

    const WAVE_FORMAT_IEEE_FLOAT_TAG: u16 = 0x0003;
    const WAVE_FORMAT_EXTENSIBLE_TAG: u16 = 0xFFFE;
    const RPC_E_CHANGED_MODE: HRESULT = 0x8001_0106u32 as i32;
    const AUDCLNT_E_DEVICE_INVALIDATED: HRESULT = 0x8889_0004u32 as i32;

    // ==================== Minimal COM vtables ====================

    #[repr(C)]
    struct IUnknownVtbl {
        query_interface:
            unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
        add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
    }

    #[repr(C)]
    struct IMMDeviceEnumeratorVtbl {
        base: IUnknownVtbl,
        enum_audio_endpoints:
            unsafe extern "system" fn(*mut c_void, i32, u32, *mut *mut c_void) -> HRESULT,
        get_default_audio_endpoint:
            unsafe extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> HRESULT,
    }

    #[repr(C)]
    struct IMMDeviceVtbl {
        base: IUnknownVtbl,
        activate: unsafe extern "system" fn(
            *mut c_void,
            *const GUID,
            u32,
            *mut c_void,
            *mut *mut c_void,
        ) -> HRESULT,
    }

    #[repr(C)]
    struct IAudioClientVtbl {
        base: IUnknownVtbl,
        initialize: unsafe extern "system" fn(
            *mut c_void,
            i32,
            u32,
            i64,
            i64,
            *const WAVEFORMATEX,
            *const GUID,
        ) -> HRESULT,
        get_buffer_size: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
        get_stream_latency: unsafe extern "system" fn(*mut c_void, *mut i64) -> HRESULT,
        get_current_padding: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
        is_format_supported: unsafe extern "system" fn(
            *mut c_void,
            i32,
            *const WAVEFORMATEX,
            *mut *mut WAVEFORMATEX,
        ) -> HRESULT,
        get_mix_format: unsafe extern "system" fn(*mut c_void, *mut *mut WAVEFORMATEX) -> HRESULT,
        get_device_period: unsafe extern "system" fn(*mut c_void, *mut i64, *mut i64) -> HRESULT,
        start: unsafe extern "system" fn(*mut c_void) -> HRESULT,
        stop: unsafe extern "system" fn(*mut c_void) -> HRESULT,
        reset: unsafe extern "system" fn(*mut c_void) -> HRESULT,
        set_event_handle: unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT,
        get_service:
            unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    }

    #[repr(C)]
    struct IAudioCaptureClientVtbl {
        base: IUnknownVtbl,
        get_buffer: unsafe extern "system" fn(
            *mut c_void,
            *mut *mut u8,
            *mut u32,
            *mut u32,
            *mut u64,
            *mut u64,
        ) -> HRESULT,
        release_buffer: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
        get_next_packet_size: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
    }

    struct ComPtr(*mut c_void);

    impl ComPtr {
        fn new(ptr: *mut c_void) -> Option<Self> {
            if ptr.is_null() {
                None
            } else {
                Some(Self(ptr))
            }
        }

        fn as_ptr(&self) -> *mut c_void {
            self.0
        }

        unsafe fn vtbl<T>(&self) -> &T {
            &*(*(self.0 as *const *const T))
        }
    }

    impl Drop for ComPtr {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let vtbl = self.vtbl::<IUnknownVtbl>();
                    (vtbl.release)(self.0);
                }
            }
        }
    }

    struct CoTaskMemGuard(*mut WAVEFORMATEX);

    impl Drop for CoTaskMemGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CoTaskMemFree(self.0.cast()) };
            }
        }
    }

    #[derive(Clone, Copy)]
    enum SampleFormat {
        Float32,
        Pcm16,
        Pcm24,
        Pcm32,
    }

    /// Windows WASAPI Loopback capture on the default console audio render endpoint.
    pub struct AudioLoopbackCapture {
        // Declared in drop order: release capture_client -> audio_client -> CoUninitialize.
        capture_client: ComPtr,
        audio_client: ComPtr,
        sample_rate: u32,
        channels: usize,
        sample_format: SampleFormat,
        com_initialized: bool,
    }

    impl AudioLoopbackCapture {
        pub fn open() -> Result<Self, String> {
            unsafe {
                let hr = CoInitializeEx(null(), COINIT_MULTITHREADED as u32);
                let com_initialized = if hr >= 0 {
                    true
                } else if hr == RPC_E_CHANGED_MODE {
                    false
                } else {
                    return Err(format!("初始化 COM 失败 (0x{:08X})", hr as u32));
                };

                let init_result = (|| -> Result<Self, String> {
                    let mut enum_raw: *mut c_void = null_mut();
                    let hr = CoCreateInstance(
                        &MMDeviceEnumerator,
                        null_mut(),
                        CLSCTX_ALL,
                        &IID_IMM_DEVICE_ENUMERATOR,
                        &mut enum_raw,
                    );
                    if hr < 0 {
                        return Err(format!("创建音频枚举器失败 (0x{:08X})", hr as u32));
                    }
                    let enumerator =
                        ComPtr::new(enum_raw).ok_or_else(|| "音频枚举器返回空指针".to_string())?;

                    let mut dev_raw: *mut c_void = null_mut();
                    let hr = (enumerator
                        .vtbl::<IMMDeviceEnumeratorVtbl>()
                        .get_default_audio_endpoint)(
                        enumerator.as_ptr(),
                        eRender,
                        eConsole,
                        &mut dev_raw,
                    );
                    if hr < 0 {
                        return Err(format!(
                            "未找到默认音频播放设备（请确认已连接扬声器或耳机，0x{:08X}）",
                            hr as u32
                        ));
                    }
                    let device =
                        ComPtr::new(dev_raw).ok_or_else(|| "默认音频设备返回空指针".to_string())?;

                    let mut client_raw: *mut c_void = null_mut();
                    let hr = (device.vtbl::<IMMDeviceVtbl>().activate)(
                        device.as_ptr(),
                        &IID_IAUDIO_CLIENT,
                        CLSCTX_ALL,
                        null_mut(),
                        &mut client_raw,
                    );
                    if hr < 0 {
                        return Err(format!("激活 IAudioClient 失败 (0x{:08X})", hr as u32));
                    }
                    let audio_client =
                        ComPtr::new(client_raw).ok_or_else(|| "IAudioClient 为空".to_string())?;

                    let mut pwfx: *mut WAVEFORMATEX = null_mut();
                    let hr = (audio_client.vtbl::<IAudioClientVtbl>().get_mix_format)(
                        audio_client.as_ptr(),
                        &mut pwfx,
                    );
                    if hr < 0 || pwfx.is_null() {
                        return Err(format!("获取系统混音格式失败 (0x{:08X})", hr as u32));
                    }
                    let _wfx_guard = CoTaskMemGuard(pwfx);

                    let wfx = ptr::read_unaligned(pwfx);
                    let sample_rate = wfx.nSamplesPerSec.max(8_000);
                    let channels = (wfx.nChannels as usize).max(1);
                    let bits = wfx.wBitsPerSample;
                    let tag = wfx.wFormatTag;

                    let sample_format = detect_sample_format(pwfx, tag, bits)?;

                    // 100 ms ring buffer (1_000_000 x 100ns units) in shared loopback mode.
                    let hr = (audio_client.vtbl::<IAudioClientVtbl>().initialize)(
                        audio_client.as_ptr(),
                        AUDCLNT_SHAREMODE_SHARED,
                        AUDCLNT_STREAMFLAGS_LOOPBACK,
                        1_000_000,
                        0,
                        pwfx,
                        null(),
                    );
                    if hr < 0 {
                        return Err(format!("初始化 WASAPI 回环采集失败 (0x{:08X})", hr as u32));
                    }

                    let mut cap_raw: *mut c_void = null_mut();
                    let hr = (audio_client.vtbl::<IAudioClientVtbl>().get_service)(
                        audio_client.as_ptr(),
                        &IID_IAUDIO_CAPTURE_CLIENT,
                        &mut cap_raw,
                    );
                    if hr < 0 {
                        return Err(format!("获取音频采集服务失败 (0x{:08X})", hr as u32));
                    }
                    let capture_client = ComPtr::new(cap_raw)
                        .ok_or_else(|| "IAudioCaptureClient 为空".to_string())?;

                    let hr = (audio_client.vtbl::<IAudioClientVtbl>().start)(audio_client.as_ptr());
                    if hr < 0 {
                        return Err(format!("启动音频采集失败 (0x{:08X})", hr as u32));
                    }

                    Ok(Self {
                        capture_client,
                        audio_client,
                        sample_rate,
                        channels,
                        sample_format,
                        com_initialized,
                    })
                })();

                if init_result.is_err() && com_initialized {
                    CoUninitialize();
                }
                init_result
            }
        }

        pub fn sample_rate(&self) -> u32 {
            self.sample_rate
        }

        /// Drain available audio packets into `out` as mono `f32` samples (`-1.0..=1.0`).
        pub fn read_mono_samples(&mut self, out: &mut Vec<f32>) -> Result<(), String> {
            out.clear();
            unsafe {
                let cap_vtbl = self.capture_client.vtbl::<IAudioCaptureClientVtbl>();
                for _ in 0..32 {
                    let mut packet_frames: u32 = 0;
                    let hr = (cap_vtbl.get_next_packet_size)(
                        self.capture_client.as_ptr(),
                        &mut packet_frames,
                    );
                    if hr == AUDCLNT_E_DEVICE_INVALIDATED {
                        return Err("默认音频播放设备已切换".to_string());
                    }
                    if hr < 0 {
                        return Err(format!("读取音频包大小失败 (0x{:08X})", hr as u32));
                    }
                    if packet_frames == 0 {
                        break;
                    }

                    let mut data: *mut u8 = null_mut();
                    let mut num_frames: u32 = 0;
                    let mut flags: u32 = 0;
                    let mut dev_pos: u64 = 0;
                    let mut qpc_pos: u64 = 0;

                    let hr = (cap_vtbl.get_buffer)(
                        self.capture_client.as_ptr(),
                        &mut data,
                        &mut num_frames,
                        &mut flags,
                        &mut dev_pos,
                        &mut qpc_pos,
                    );
                    if hr == AUDCLNT_E_DEVICE_INVALIDATED {
                        return Err("默认音频播放设备已切换".to_string());
                    }
                    if hr < 0 {
                        return Err(format!("获取音频缓冲区失败 (0x{:08X})", hr as u32));
                    }

                    let silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT as u32) != 0;
                    if !silent && !data.is_null() && num_frames > 0 {
                        decode_to_mono(
                            data,
                            num_frames as usize,
                            self.channels,
                            self.sample_format,
                            out,
                        );
                    }

                    let _ = (cap_vtbl.release_buffer)(self.capture_client.as_ptr(), num_frames);

                    if out.len() >= 8192 {
                        break;
                    }
                }
            }
            Ok(())
        }
    }

    impl Drop for AudioLoopbackCapture {
        fn drop(&mut self) {
            unsafe {
                let _ =
                    (self.audio_client.vtbl::<IAudioClientVtbl>().stop)(self.audio_client.as_ptr());
            }
            // Note: `capture_client` and `audio_client` drop AFTER `Drop::drop` returns,
            // so we must NOT call `CoUninitialize` before COM pointers are released!
            // Release them explicitly first, then null out before `CoUninitialize`.
            unsafe {
                if !self.capture_client.0.is_null() {
                    (self.capture_client.vtbl::<IUnknownVtbl>().release)(self.capture_client.0);
                    self.capture_client.0 = null_mut();
                }
                if !self.audio_client.0.is_null() {
                    (self.audio_client.vtbl::<IUnknownVtbl>().release)(self.audio_client.0);
                    self.audio_client.0 = null_mut();
                }
                if self.com_initialized {
                    CoUninitialize();
                }
            }
        }
    }

    fn guid_eq(a: &GUID, b: &GUID) -> bool {
        a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4
    }

    unsafe fn detect_sample_format(
        pwfx: *const WAVEFORMATEX,
        tag: u16,
        bits: u16,
    ) -> Result<SampleFormat, String> {
        let is_float = if tag == WAVE_FORMAT_IEEE_FLOAT_TAG {
            true
        } else if tag == WAVE_FORMAT_EXTENSIBLE_TAG {
            let ext = ptr::read_unaligned(pwfx.cast::<WAVEFORMATEXTENSIBLE>());
            let sub = ext.SubFormat;
            if guid_eq(&sub, &KSDATAFORMAT_SUBTYPE_IEEE_FLOAT) {
                true
            } else if guid_eq(&sub, &KSDATAFORMAT_SUBTYPE_PCM) {
                false
            } else {
                return Err("不支持的系统音频混音子格式".to_string());
            }
        } else if tag as u32 == WAVE_FORMAT_PCM {
            false
        } else {
            return Err(format!("不支持的系统音频格式标签 0x{tag:04X}"));
        };

        if is_float && bits == 32 {
            Ok(SampleFormat::Float32)
        } else if !is_float && bits == 16 {
            Ok(SampleFormat::Pcm16)
        } else if !is_float && bits == 24 {
            Ok(SampleFormat::Pcm24)
        } else if !is_float && bits == 32 {
            Ok(SampleFormat::Pcm32)
        } else {
            Err(format!("不支持的系统音频位深 ({bits}-bit)"))
        }
    }

    unsafe fn decode_to_mono(
        data: *const u8,
        frames: usize,
        channels: usize,
        fmt: SampleFormat,
        out: &mut Vec<f32>,
    ) {
        let inv_ch = 1.0 / channels as f32;
        out.reserve(frames);
        match fmt {
            SampleFormat::Float32 => {
                let stride = channels * 4;
                for f in 0..frames {
                    let base = data.add(f * stride);
                    let mut acc = 0.0f32;
                    for c in 0..channels {
                        acc += ptr::read_unaligned(base.add(c * 4).cast::<f32>());
                    }
                    out.push(acc * inv_ch);
                }
            }
            SampleFormat::Pcm16 => {
                let stride = channels * 2;
                for f in 0..frames {
                    let base = data.add(f * stride);
                    let mut acc = 0.0f32;
                    for c in 0..channels {
                        let v = ptr::read_unaligned(base.add(c * 2).cast::<i16>());
                        acc += v as f32 / 32768.0;
                    }
                    out.push(acc * inv_ch);
                }
            }
            SampleFormat::Pcm24 => {
                let stride = channels * 3;
                for f in 0..frames {
                    let base = data.add(f * stride);
                    let mut acc = 0.0f32;
                    for c in 0..channels {
                        let p = base.add(c * 3);
                        let b0 = *p as i32;
                        let b1 = *p.add(1) as i32;
                        let b2 = *p.add(2) as i8 as i32; // sign-extend MSB
                        let v = b0 | (b1 << 8) | (b2 << 16);
                        acc += v as f32 / 8_388_608.0;
                    }
                    out.push(acc * inv_ch);
                }
            }
            SampleFormat::Pcm32 => {
                let stride = channels * 4;
                for f in 0..frames {
                    let base = data.add(f * stride);
                    let mut acc = 0.0f32;
                    for c in 0..channels {
                        let v = ptr::read_unaligned(base.add(c * 4).cast::<i32>());
                        acc += v as f32 / 2_147_483_648.0;
                    }
                    out.push(acc * inv_ch);
                }
            }
        }
    }

    // ==================== GDI Screen Sampler ====================

    struct ScreenDcGuard(HDC);

    impl Drop for ScreenDcGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    ReleaseDC(null_mut(), self.0);
                }
            }
        }
    }

    /// Reusable GDI desktop downsampler producing a `16 x 7` RGB grid with zero per-frame allocations.
    pub struct ScreenSampler {
        mem_dc: HDC,
        bitmap: HBITMAP,
        old_obj: HGDIOBJ,
    }

    impl ScreenSampler {
        pub fn new() -> Result<Self, String> {
            unsafe {
                let screen_dc = GetDC(null_mut());
                if screen_dc.is_null() {
                    return Err("无法获取主显示器 DC".to_string());
                }
                let _guard = ScreenDcGuard(screen_dc);

                let mem_dc = CreateCompatibleDC(screen_dc);
                if mem_dc.is_null() {
                    return Err("创建兼容内存 DC 失败".to_string());
                }
                let bitmap =
                    CreateCompatibleBitmap(screen_dc, SCREEN_GRID_W as i32, SCREEN_GRID_H as i32);
                if bitmap.is_null() {
                    DeleteDC(mem_dc);
                    return Err("创建 16×7 采样位图失败".to_string());
                }
                let old_obj = SelectObject(mem_dc, bitmap);
                SetStretchBltMode(mem_dc, HALFTONE);

                Ok(Self {
                    mem_dc,
                    bitmap,
                    old_obj,
                })
            }
        }

        pub fn capture_grid(&mut self) -> Result<[[u8; 3]; SCREEN_GRID_LEN], String> {
            unsafe {
                let screen_w = GetSystemMetrics(SM_CXSCREEN);
                let screen_h = GetSystemMetrics(SM_CYSCREEN);
                if screen_w <= 0 || screen_h <= 0 {
                    return Err("无法读取主显示器分辨率".to_string());
                }

                let screen_dc = GetDC(null_mut());
                if screen_dc.is_null() {
                    return Err("无法获取主显示器 DC".to_string());
                }
                let _guard = ScreenDcGuard(screen_dc);

                let ok = StretchBlt(
                    self.mem_dc,
                    0,
                    0,
                    SCREEN_GRID_W as i32,
                    SCREEN_GRID_H as i32,
                    screen_dc,
                    0,
                    0,
                    screen_w,
                    screen_h,
                    SRCCOPY,
                );
                if ok == 0 {
                    return Err("屏幕拾色 StretchBlt 失败".to_string());
                }

                let mut bmi: BITMAPINFO = zeroed();
                bmi.bmiHeader = BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: SCREEN_GRID_W as i32,
                    biHeight: -(SCREEN_GRID_H as i32), // top-down DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..zeroed()
                };

                let mut bgra = [0u8; SCREEN_GRID_LEN * 4];
                let lines = GetDIBits(
                    self.mem_dc,
                    self.bitmap,
                    0,
                    SCREEN_GRID_H as u32,
                    bgra.as_mut_ptr().cast(),
                    &mut bmi,
                    DIB_RGB_COLORS,
                );
                if lines == 0 {
                    return Err("读取屏幕像素缓冲失败".to_string());
                }

                let mut out = [[0u8; 3]; SCREEN_GRID_LEN];
                for (i, px) in bgra.as_chunks::<4>().0.iter().enumerate() {
                    out[i] = [px[2], px[1], px[0]]; // BGRA -> RGB
                }
                Ok(out)
            }
        }
    }

    impl Drop for ScreenSampler {
        fn drop(&mut self) {
            unsafe {
                if !self.mem_dc.is_null() {
                    if !self.old_obj.is_null() {
                        SelectObject(self.mem_dc, self.old_obj);
                    }
                    if !self.bitmap.is_null() {
                        DeleteObject(self.bitmap);
                    }
                    DeleteDC(self.mem_dc);
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::SCREEN_GRID_LEN;

    pub struct AudioLoopbackCapture;

    impl AudioLoopbackCapture {
        pub fn open() -> Result<Self, String> {
            Err("WASAPI 音频采集仅在 Windows 平台可用".to_string())
        }

        pub fn sample_rate(&self) -> u32 {
            48_000
        }

        pub fn read_mono_samples(&mut self, out: &mut Vec<f32>) -> Result<(), String> {
            out.clear();
            Ok(())
        }
    }

    pub struct ScreenSampler;

    impl ScreenSampler {
        pub fn new() -> Result<Self, String> {
            Err("GDI 屏幕拾色仅在 Windows 平台可用".to_string())
        }

        pub fn capture_grid(&mut self) -> Result<[[u8; 3]; SCREEN_GRID_LEN], String> {
            Ok([[0, 0, 0]; SCREEN_GRID_LEN])
        }
    }
}

pub use imp::{AudioLoopbackCapture, ScreenSampler};

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn smoke_test_gdi_screen_sampler() {
        let mut sampler = ScreenSampler::new().expect("ScreenSampler::new failed");
        let grid = sampler.capture_grid().expect("capture_grid failed");
        assert_eq!(grid.len(), SCREEN_GRID_LEN);
    }

    #[test]
    fn smoke_test_wasapi_loopback_lifecycle() {
        match AudioLoopbackCapture::open() {
            Ok(mut cap) => {
                assert!(cap.sample_rate() >= 8_000);
                let mut buf = Vec::new();
                cap.read_mono_samples(&mut buf)
                    .expect("read_mono_samples failed");
                // Drop exercises Stop() + Release() + CoUninitialize()
            }
            Err(e) => {
                // Headless CI runners may have no active audio render endpoint.
                assert!(
                    e.contains("音频") || e.contains("0x"),
                    "unexpected audio open error: {e}"
                );
            }
        }
    }
}
