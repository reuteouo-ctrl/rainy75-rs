use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::layout::{BOARD_UNITS_H, BOARD_UNITS_W, RAINY75_KEYS};
use crate::protocol::{CAPS_INDICATOR_LIGHT_INDEX, CAPS_LIGHT_INDEX, LED_COUNT_KEYS};

/// Number of logarithmically spaced frequency bands for audio reactive modes.
pub const SPECTRUM_BANDS: usize = 16;

/// Dimensions of the downsampled desktop grid used for Screen Ambilight.
pub const SCREEN_GRID_W: usize = 16;
pub const SCREEN_GRID_H: usize = 7;
pub const SCREEN_GRID_LEN: usize = SCREEN_GRID_W * SCREEN_GRID_H;

/// Window size for the Goertzel audio spectrum analyzer (~21.3 ms at 48 kHz).
const AUDIO_WINDOW_LEN: usize = 1024;

/// Log-spaced band center frequencies (Hz) spanning sub-bass to crisp treble.
const BAND_FREQS_HZ: [f32; SPECTRUM_BANDS] = [
    60.0, 88.0, 128.0, 185.0, 265.0, 380.0, 540.0, 770.0, 1100.0, 1550.0, 2200.0, 3100.0, 4400.0,
    6200.0, 8600.0, 12000.0,
];

/// USB-only (`0x0C`) volatile RAM realtime lighting modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RealtimeFxMode {
    #[default]
    Off,
    MusicSpectrum,
    MusicPulse,
    ScreenAmbilight,
}

impl RealtimeFxMode {
    pub const ALL: [Self; 4] = [
        Self::Off,
        Self::MusicSpectrum,
        Self::MusicPulse,
        Self::ScreenAmbilight,
    ];

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Off => "关闭（恢复板载灯效）",
            Self::MusicSpectrum => "音频频谱律动",
            Self::MusicPulse => "音频能量脉冲",
            Self::ScreenAmbilight => "屏幕拾色氛围灯",
        }
    }

    pub fn is_audio(self) -> bool {
        matches!(self, Self::MusicSpectrum | Self::MusicPulse)
    }

    pub fn is_active(self) -> bool {
        self != Self::Off
    }
}

/// Color palettes for audio-reactive lighting modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AudioPalette {
    #[default]
    CyberNeon,
    AuroraCyan,
    LavaFlame,
    PureWhite,
}

impl AudioPalette {
    pub const ALL: [Self; 4] = [
        Self::CyberNeon,
        Self::AuroraCyan,
        Self::LavaFlame,
        Self::PureWhite,
    ];

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::CyberNeon => "赛博霓虹",
            Self::AuroraCyan => "极光青翠",
            Self::LavaFlame => "熔岩烈焰",
            Self::PureWhite => "冰川纯白",
        }
    }

    /// Sample an RGB color along `[0.0, 1.0]`.
    pub fn sample(self, t: f32) -> [f32; 3] {
        let t = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let stops: &[[f32; 3]; 3] = match self {
            Self::CyberNeon => &[
                [30.0, 210.0, 255.0],
                [148.0, 82.0, 255.0],
                [255.0, 48.0, 168.0],
            ],
            Self::AuroraCyan => &[
                [24.0, 118.0, 255.0],
                [16.0, 224.0, 188.0],
                [140.0, 255.0, 148.0],
            ],
            Self::LavaFlame => &[
                [220.0, 24.0, 38.0],
                [255.0, 116.0, 18.0],
                [255.0, 226.0, 74.0],
            ],
            Self::PureWhite => &[
                [120.0, 185.0, 255.0],
                [215.0, 238.0, 255.0],
                [255.0, 255.0, 255.0],
            ],
        };
        if t <= 0.5 {
            lerp_rgb(stops[0], stops[1], t * 2.0)
        } else {
            lerp_rgb(stops[1], stops[2], (t - 0.5) * 2.0)
        }
    }
}

/// Configuration for the host-driven USB `0x0C` realtime lighting stream.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RealtimeFxConfig {
    pub mode: RealtimeFxMode,
    pub palette: AudioPalette,
    /// Input gain / saturation responsiveness (`0.2..=5.0`).
    pub sensitivity: f32,
    /// Temporal frame smoothing (`0.0..=0.95`, higher = smoother/slower decay).
    pub smoothing: f32,
    /// Hardware brightness cap (`0..=240`).
    pub brightness: u8,
}

impl Default for RealtimeFxConfig {
    fn default() -> Self {
        Self {
            mode: RealtimeFxMode::Off,
            palette: AudioPalette::CyberNeon,
            sensitivity: 1.6,
            smoothing: 0.55,
            brightness: 200,
        }
    }
}

impl RealtimeFxConfig {
    pub fn sanitized(mut self) -> Self {
        self.sensitivity = if self.sensitivity.is_finite() {
            self.sensitivity.clamp(0.2, 5.0)
        } else {
            1.6
        };
        self.smoothing = if self.smoothing.is_finite() {
            self.smoothing.clamp(0.0, 0.95)
        } else {
            0.55
        };
        self.brightness = self.brightness.min(240);
        self
    }
}

/// Pure-Rust 16-band logarithmic Goertzel audio spectrum analyzer with adaptive gain.
pub struct AudioSpectrumAnalyzer {
    ring: [f32; AUDIO_WINDOW_LEN],
    write_pos: usize,
    hann: [f32; AUDIO_WINDOW_LEN],
    bands: [f32; SPECTRUM_BANDS],
    peak_tracker: f32,
}

impl Default for AudioSpectrumAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioSpectrumAnalyzer {
    pub fn new() -> Self {
        let mut hann = [0.0f32; AUDIO_WINDOW_LEN];
        let denom = (AUDIO_WINDOW_LEN - 1) as f32;
        for (i, w) in hann.iter_mut().enumerate() {
            *w = 0.5 * (1.0 - (2.0 * PI * i as f32 / denom).cos());
        }
        Self {
            ring: [0.0; AUDIO_WINDOW_LEN],
            write_pos: 0,
            hann,
            bands: [0.0; SPECTRUM_BANDS],
            peak_tracker: 0.18,
        }
    }

    pub fn reset(&mut self) {
        self.ring.fill(0.0);
        self.write_pos = 0;
        self.bands.fill(0.0);
        self.peak_tracker = 0.18;
    }

    /// Push mono PCM samples (`-1.0..=1.0`) and compute 16 normalized spectrum bands (`0.0..=1.0`).
    /// Passing an empty slice smoothly decays bands toward silence.
    pub fn process_mono_samples(
        &mut self,
        samples: &[f32],
        sample_rate: u32,
        sensitivity: f32,
        smoothing: f32,
    ) -> [f32; SPECTRUM_BANDS] {
        let sens = if sensitivity.is_finite() {
            sensitivity.clamp(0.2, 5.0)
        } else {
            1.6
        };
        let smooth = if smoothing.is_finite() {
            smoothing.clamp(0.0, 0.95)
        } else {
            0.55
        };

        if samples.is_empty() {
            // Decay ring & bands smoothly when WASAPI delivers no active audio packets.
            let decay = 0.72 + 0.22 * smooth;
            for b in &mut self.bands {
                *b *= decay;
                if *b < 0.002 {
                    *b = 0.0;
                }
            }
            self.peak_tracker = (self.peak_tracker * 0.985).max(0.14);
            return self.bands;
        }

        // Write incoming sanitized samples into circular window.
        let take_start = samples.len().saturating_sub(AUDIO_WINDOW_LEN);
        for &raw in &samples[take_start..] {
            let s = if raw.is_finite() {
                raw.clamp(-4.0, 4.0)
            } else {
                0.0
            };
            self.ring[self.write_pos] = s;
            self.write_pos = (self.write_pos + 1) % AUDIO_WINDOW_LEN;
        }

        let sr = (sample_rate.clamp(8_000, 192_000)) as f32;
        let nyquist = sr * 0.48;

        // Build contiguous Hann-windowed analysis frame.
        let mut windowed = [0.0f32; AUDIO_WINDOW_LEN];
        let mut energy_sum = 0.0f32;
        for i in 0..AUDIO_WINDOW_LEN {
            let idx = (self.write_pos + i) % AUDIO_WINDOW_LEN;
            let v = self.ring[idx] * self.hann[i];
            windowed[i] = v;
            energy_sum += v * v;
        }

        // Silence gate avoids amplifying floating-point noise floor.
        let rms = (energy_sum / AUDIO_WINDOW_LEN as f32).sqrt();
        if rms < 1.0e-4 {
            let decay = 0.70 + 0.22 * smooth;
            for b in &mut self.bands {
                *b *= decay;
                if *b < 0.002 {
                    *b = 0.0;
                }
            }
            return self.bands;
        }

        let mut raw_mags = [0.0f32; SPECTRUM_BANDS];
        let mut frame_max = 0.0f32;

        for (bi, &freq) in BAND_FREQS_HZ.iter().enumerate() {
            if freq >= nyquist {
                continue;
            }
            let omega = 2.0 * PI * freq / sr;
            let coeff = 2.0 * omega.cos();
            let mut s1 = 0.0f32;
            let mut s2 = 0.0f32;
            for &x in &windowed {
                let s0 = x + coeff * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            let power = (s1 * s1 + s2 * s2 - coeff * s1 * s2).max(0.0);
            // Normalize amplitude by window length; apply mild pink-noise tilt compensation.
            let tilt = 1.0 + (bi as f32 / SPECTRUM_BANDS as f32) * 1.45;
            let mag = (power.sqrt() / (AUDIO_WINDOW_LEN as f32 * 0.25)) * tilt;
            raw_mags[bi] = mag;
            if mag > frame_max {
                frame_max = mag;
            }
        }

        // Adaptive peak ceiling: rises quickly on loud beats, relaxes gradually on quiet passages.
        if frame_max > self.peak_tracker {
            self.peak_tracker = self.peak_tracker * 0.65 + frame_max * 0.35;
        } else {
            self.peak_tracker = (self.peak_tracker * 0.992).max(0.14);
        }

        let attack_alpha = (1.0 - smooth * 0.55).clamp(0.25, 1.0);
        let decay_alpha = (1.0 - smooth * 0.88).clamp(0.08, 0.95);

        for (bi, &mag) in raw_mags.iter().enumerate() {
            let norm = (mag / self.peak_tracker.max(0.08)) * sens;
            // Soft log compression keeps quiet detail visible without harsh clipping.
            let target = ((norm * 2.2).ln_1p() / 3.2_f32.ln_1p()).clamp(0.0, 1.0);
            let prev = self.bands[bi];
            let alpha = if target >= prev {
                attack_alpha
            } else {
                decay_alpha
            };
            self.bands[bi] = (prev + (target - prev) * alpha).clamp(0.0, 1.0);
        }

        self.bands
    }
}

/// Stateful renderer turning audio bands or downsampled screen grids into Rainy75 V2 RGB frames.
pub struct RealtimeFxEngine {
    smoothed: [[f32; 3]; LED_COUNT_KEYS],
    phase: f32,
}

impl Default for RealtimeFxEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl RealtimeFxEngine {
    pub fn new() -> Self {
        Self {
            smoothed: [[0.0; 3]; LED_COUNT_KEYS],
            phase: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.smoothed = [[0.0; 3]; LED_COUNT_KEYS];
        self.phase = 0.0;
    }

    /// Render an audio-reactive frame (`MusicSpectrum` or `MusicPulse`).
    pub fn render_audio(
        &mut self,
        cfg: &RealtimeFxConfig,
        bands: &[f32; SPECTRUM_BANDS],
        dt_secs: f32,
    ) -> [[u8; 3]; LED_COUNT_KEYS] {
        let cfg = cfg.sanitized();
        let dt = if dt_secs.is_finite() {
            dt_secs.clamp(0.001, 0.25)
        } else {
            0.033
        };
        let scale = cfg.brightness as f32 / 240.0;

        let mut clean_bands = [0.0f32; SPECTRUM_BANDS];
        for (dst, &src) in clean_bands.iter_mut().zip(bands.iter()) {
            *dst = if src.is_finite() {
                src.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }

        let bass = (clean_bands[0] + clean_bands[1] + clean_bands[2] + clean_bands[3]) * 0.25;
        let mid = (clean_bands[4]
            + clean_bands[5]
            + clean_bands[6]
            + clean_bands[7]
            + clean_bands[8]
            + clean_bands[9])
            / 6.0;
        let treble = (clean_bands[10]
            + clean_bands[11]
            + clean_bands[12]
            + clean_bands[13]
            + clean_bands[14]
            + clean_bands[15])
            / 6.0;

        self.phase = (self.phase + dt * (0.45 + bass * 2.2)) % 1.0;

        let mut targets = [[0.0f32; 3]; LED_COUNT_KEYS];
        match cfg.mode {
            RealtimeFxMode::MusicSpectrum => {
                for k in &RAINY75_KEYS {
                    let nx = ((k.x + k.w * 0.5) / BOARD_UNITS_W).clamp(0.0, 1.0);
                    let ny = ((k.y + k.h * 0.5) / BOARD_UNITS_H).clamp(0.0, 1.0);
                    // Bottom row = 0.0, top row = 1.0.
                    let height_pos = 1.0 - ny;

                    let f_idx = nx * (SPECTRUM_BANDS - 1) as f32;
                    let i0 = (f_idx.floor() as usize).min(SPECTRUM_BANDS - 1);
                    let i1 = (i0 + 1).min(SPECTRUM_BANDS - 1);
                    let frac = f_idx - i0 as f32;
                    let level = clean_bands[i0] * (1.0 - frac) + clean_bands[i1] * frac;

                    // Soft vertical bar transition with subtle ambient floor.
                    let bar_fill = ((level - height_pos + 0.16) / 0.22).clamp(0.0, 1.0);
                    let intensity = (0.06 + 0.94 * bar_fill).min(1.0);
                    let color_t = (nx * 0.65 + height_pos * 0.35).clamp(0.0, 1.0);
                    let base = cfg.palette.sample(color_t);
                    targets[k.led_index as usize] = [
                        base[0] * intensity,
                        base[1] * intensity,
                        base[2] * intensity,
                    ];
                }
            }
            RealtimeFxMode::MusicPulse => {
                for k in &RAINY75_KEYS {
                    let nx = ((k.x + k.w * 0.5) / BOARD_UNITS_W).clamp(0.0, 1.0);
                    let ny = ((k.y + k.h * 0.5) / BOARD_UNITS_H).clamp(0.0, 1.0);
                    let dx = nx - 0.5;
                    let dy = (ny - 0.5) * 0.72;
                    let dist = (dx * dx + dy * dy).sqrt() * 2.0; // ~0.0 center .. ~1.15 corners

                    let wave = ((dist * 3.8 - self.phase * 2.0 * PI).cos() * 0.5 + 0.5) * mid;
                    let core = ((1.0 - dist * 0.75).max(0.0)) * (0.20 + bass * 0.95);
                    let edge_spark = dist.clamp(0.0, 1.0) * treble * 0.75;
                    let intensity = (0.08 + core + wave * 0.45 + edge_spark).clamp(0.0, 1.0);

                    let color_t = (dist * 0.75 + self.phase * 0.25).fract();
                    let base = cfg.palette.sample(color_t);
                    targets[k.led_index as usize] = [
                        base[0] * intensity,
                        base[1] * intensity,
                        base[2] * intensity,
                    ];
                }
            }
            RealtimeFxMode::Off | RealtimeFxMode::ScreenAmbilight => {}
        }

        // Mirror Caps Lock companion indicator LED (#45 -> #46).
        targets[CAPS_INDICATOR_LIGHT_INDEX] = targets[CAPS_LIGHT_INDEX];

        // Light frame-level smoothing (bands already carry most temporal smoothing).
        let blend = (1.0 - cfg.smoothing * 0.45).clamp(0.2, 1.0);
        self.apply_smoothing_and_quantize(&targets, blend, scale)
    }

    /// Render a Screen Ambilight frame from a `16 x 7` downsampled desktop RGB grid.
    pub fn render_ambilight(
        &mut self,
        cfg: &RealtimeFxConfig,
        grid: &[[u8; 3]; SCREEN_GRID_LEN],
    ) -> [[u8; 3]; LED_COUNT_KEYS] {
        let cfg = cfg.sanitized();
        let scale = cfg.brightness as f32 / 240.0;
        // Map sensitivity (0.2..=5.0) to gentle saturation boost (0.8..=1.8).
        let sat_boost = (0.85 + cfg.sensitivity * 0.25).clamp(0.8, 1.8);

        let mut targets = [[0.0f32; 3]; LED_COUNT_KEYS];
        for k in &RAINY75_KEYS {
            let nx = ((k.x + k.w * 0.5) / BOARD_UNITS_W).clamp(0.0, 1.0);
            let ny = ((k.y + k.h * 0.5) / BOARD_UNITS_H).clamp(0.0, 1.0);

            let rgb = sample_grid_bilinear(grid, nx, ny);
            targets[k.led_index as usize] = boost_saturation_and_gamma(rgb, sat_boost);
        }

        targets[CAPS_INDICATOR_LIGHT_INDEX] = targets[CAPS_LIGHT_INDEX];

        let blend = (1.0 - cfg.smoothing * 0.85).clamp(0.08, 1.0);
        self.apply_smoothing_and_quantize(&targets, blend, scale)
    }

    fn apply_smoothing_and_quantize(
        &mut self,
        targets: &[[f32; 3]; LED_COUNT_KEYS],
        blend: f32,
        brightness_scale: f32,
    ) -> [[u8; 3]; LED_COUNT_KEYS] {
        let mut out = [[0u8; 3]; LED_COUNT_KEYS];
        for i in 0..LED_COUNT_KEYS {
            for c in 0..3 {
                let next = self.smoothed[i][c] + (targets[i][c] - self.smoothed[i][c]) * blend;
                self.smoothed[i][c] = next.clamp(0.0, 255.0);
                out[i][c] = (self.smoothed[i][c] * brightness_scale)
                    .round()
                    .clamp(0.0, 255.0) as u8;
            }
        }
        // Guarantee strict Caps companion parity after rounding.
        out[CAPS_INDICATOR_LIGHT_INDEX] = out[CAPS_LIGHT_INDEX];
        out
    }
}

fn lerp_rgb(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn sample_grid_bilinear(grid: &[[u8; 3]; SCREEN_GRID_LEN], nx: f32, ny: f32) -> [f32; 3] {
    let gx = nx * (SCREEN_GRID_W - 1) as f32;
    let gy = ny * (SCREEN_GRID_H - 1) as f32;
    let x0 = (gx.floor() as usize).min(SCREEN_GRID_W - 1);
    let y0 = (gy.floor() as usize).min(SCREEN_GRID_H - 1);
    let x1 = (x0 + 1).min(SCREEN_GRID_W - 1);
    let y1 = (y0 + 1).min(SCREEN_GRID_H - 1);
    let fx = gx - x0 as f32;
    let fy = gy - y0 as f32;

    let c00 = grid[y0 * SCREEN_GRID_W + x0];
    let c10 = grid[y0 * SCREEN_GRID_W + x1];
    let c01 = grid[y1 * SCREEN_GRID_W + x0];
    let c11 = grid[y1 * SCREEN_GRID_W + x1];

    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let top = c00[i] as f32 * (1.0 - fx) + c10[i] as f32 * fx;
        let bot = c01[i] as f32 * (1.0 - fx) + c11[i] as f32 * fx;
        out[i] = top * (1.0 - fy) + bot * fy;
    }
    out
}

fn boost_saturation_and_gamma(rgb: [f32; 3], sat_boost: f32) -> [f32; 3] {
    let luma = 0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2];
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let boosted = (luma + (rgb[i] - luma) * sat_boost).clamp(0.0, 255.0);
        // Mild gamma curve (~0.9) keeps LED colors vivid without blowing out highlights.
        let norm = (boosted / 255.0).powf(0.92);
        out[i] = (norm * 255.0).clamp(0.0, 255.0);
    }
    out
}
