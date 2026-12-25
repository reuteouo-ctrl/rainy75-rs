use rainy75_core::device::validate_advanced_key_record;
use rainy75_core::protocol::{
    build_read_param_frame, build_realtime_rgb_usb_frame, build_write_param_frame, chunk_size_for,
    pad_report, parse_input_report, rgb565_to_rgb888, rgb888_to_rgb565, sum16, ParsedFrame,
    HID_REPORT_PAYLOAD_SIZE, MAX_PACKET_DATA_BYTES,
};
use rainy75_core::{
    default_layer_keycodes, is_firmware_reserved, key_index_to_light_index, AdvancedKeyRecord,
    AudioPalette, AudioSpectrumAnalyzer, ConnectionKind, DeviceSnapshot, ExportedProfile,
    LightingConfig, MacroAction, MacroBinding, MacroStopType, Rainy75Client, RealtimeFxConfig,
    RealtimeFxEngine, RealtimeFxMode, SocdMode, KEY_COUNT_PHYSICAL, KEY_COUNT_TOTAL, LAYER_COUNT,
    LED_COUNT_KEYS, SCREEN_GRID_LEN, SPECTRUM_BANDS,
};

struct XorShift64(u64);
impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn next_u8(&mut self) -> u8 {
        (self.next_u64() & 0xFF) as u8
    }
}

#[test]
fn fuzz_parse_input_report_20000_adversarial_frames() {
    let mut rng = XorShift64(0xDEAD_BEEF_CAFE_BABE);
    // 1. Completely random lengths & bytes (0..=260)
    for _ in 0..10_000 {
        let len = (rng.next_u64() % 261) as usize;
        let mut buf = vec![0u8; len];
        for b in &mut buf {
            *b = rng.next_u8();
        }
        let _ = parse_input_report(&buf);
    }

    // 2. Targeted adversarial frames starting with 0xBE and valid/malicious opcodes & lengths
    let opcodes = [
        0x0C, 0x1A, 0x1D, 0x65, 0x93, 0xBB, 0xC0, 0xD1, 0xDF, 0xE3, 0xE4, 0xF7, 0x00, 0xFF,
    ];
    for _ in 0..10_000 {
        let mut buf = [0u8; 256];
        buf[0] = 0xBE;
        buf[1] = opcodes[(rng.next_u64() as usize) % opcodes.len()];
        buf[2] = rng.next_u8();
        for b in &mut buf[3..] {
            *b = rng.next_u8();
        }
        let decl = buf[2] as usize;
        if (4..=256).contains(&decl) && (rng.next_u8() & 1) == 0 {
            buf[decl - 1] = 0xED;
        }
        let _ = parse_input_report(&buf);
    }
}

#[test]
fn test_malformed_frames_strictly_rejected() {
    // Empty & short buffers
    for len in 0..4 {
        assert!(parse_input_report(&vec![0xBE; len]).is_err());
    }
    // Wrong start byte
    assert!(parse_input_report(&[0xAA, 0xE3, 0x05, 0x00, 0xED]).is_err());
    // Wrong end byte
    assert!(parse_input_report(&[0xBE, 0xE3, 0x05, 0x00, 0xEE]).is_err());
    // Declared length larger than buffer
    assert!(
        parse_input_report(&[0xBE, 0xE4, 0x20, 0x45, 0x01, 0x00, 0x00, 0x00, 0x00, 0xED]).is_err()
    );
    // E4 declared_len != 10 + data_len
    assert!(parse_input_report(&[
        0xBE, 0xE4, 0x0B, 0x45, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0xED
    ])
    .is_err());
    // E3 ACK wrong length
    assert!(parse_input_report(&[0xBE, 0xE3, 0x04, 0xED]).is_err());
    // C0 wrong length
    assert!(parse_input_report(&[0xBE, 0xC0, 0x06, 0x00, 0x00, 0xED]).is_err());
    // Battery invalid length (7 bytes)
    assert!(parse_input_report(&[0xBE, 0xBB, 0x07, 50, 0, 0, 0xED]).is_err());
    // Valid 14-byte extended battery frame
    let bat14 = [
        0xBE, 0xBB, 0x0E, 92, 2, 0x10, 0x00, 0x85, 0x10, 0x00, 0x00, 0x00, 0x00, 0xED,
    ];
    assert_eq!(
        parse_input_report(&bat14).unwrap(),
        ParsedFrame::Battery {
            percent: 92,
            charge_state: 2,
            extended_voltage_mv: Some(0x1085),
        }
    );
}

#[test]
fn test_sum16_wraparound_and_packet_boundaries() {
    // 257 * 0xFF = 65535 -> + 1 wraps cleanly to 0
    let mut big = vec![0xFFu8; 257];
    assert_eq!(sum16(&big), 0xFFFF);
    big.push(1);
    assert_eq!(sum16(&big), 0x0000);

    // pad_report rejects > 256 bytes
    assert!(pad_report(&[0u8; HID_REPORT_PAYLOAD_SIZE]).is_ok());
    assert!(pad_report(&[0u8; HID_REPORT_PAYLOAD_SIZE + 1]).is_err());

    // build_write_param_frame boundaries
    assert!(build_write_param_frame(0x02, 0, &[]).is_err());
    assert!(build_write_param_frame(0x02, 0, &[1u8; MAX_PACKET_DATA_BYTES]).is_ok());
    assert!(build_write_param_frame(0x02, 0, &[1u8; MAX_PACKET_DATA_BYTES + 1]).is_err());

    // chunk_size_for invariants across all element sizes
    for elem in 1..=64 {
        for rem in [1, elem, 240, 245, 246, 512, 6556] {
            let c = chunk_size_for(rem, elem);
            assert!((1..=MAX_PACKET_DATA_BYTES).contains(&c) && c <= rem);
            if rem > MAX_PACKET_DATA_BYTES {
                assert_eq!(c % elem, 0);
            }
        }
    }

    // USB realtime frame checksum & delimiters
    let rgb565 = [0xAAu8; LED_COUNT_KEYS * 2];
    let frame = build_realtime_rgb_usb_frame(&rgb565);
    assert_eq!(frame[0], 0xBE);
    assert_eq!(frame[1], 0x0C);
    assert_eq!(frame[2], 0xAA);
    assert_eq!(frame[169], 0xED);
    assert_eq!(
        u16::from_le_bytes([frame[167], frame[168]]),
        sum16(&frame[..167])
    );

    // E4 read request always 10 bytes with valid checksum
    let req = build_read_param_frame(0x86, 0x1234, 3);
    assert_eq!(req[0], 0xBE);
    assert_eq!(req[9], 0xED);
    assert_eq!(u16::from_le_bytes([req[7], req[8]]), sum16(&req[..7]));
}

#[test]
fn test_model_parsing_robustness_and_roundtrips() {
    // MacroAction::from_bytes must never panic on short slices
    for len in 0..=8 {
        let _ = MacroAction::from_bytes(&vec![0x55; len]);
    }
    let act = MacroAction {
        keycode: -8,
        pressed: true,
        delay_ms: 1234,
    };
    assert_eq!(MacroAction::from_bytes(&act.to_bytes()), act);

    // LightingConfig clamps brightness <= 240 and preserves reserved byte 6
    let cfg = LightingConfig {
        enabled: true,
        mode: 17,
        hue: 180,
        saturation: 200,
        brightness: 255, // over max 240
        speed: 99,
        direction: 1,
        reserved: 0x5A,
        color_mode: 0,
    };
    let round = LightingConfig::from_bytes(&cfg.to_bytes());
    assert_eq!(round.brightness, 240);
    assert_eq!(round.reserved, 0x5A);
    assert_eq!(round.mode, 17);
    assert!(round.enabled);

    // AdvancedKeyRecord roundtrips & validation boundaries
    let cases = [
        AdvancedKeyRecord::Disabled,
        AdvancedKeyRecord::ModTap {
            layer: 0,
            key1: 45,
            output_keycode: -8,
            hold_10ms: 30,
        },
        AdvancedKeyRecord::ToggleHold {
            layer: 1,
            key1: 30,
            output_keycode: 402,
            hold_10ms: 25,
        },
        AdvancedKeyRecord::Socd {
            layer: 0,
            key1: 46,
            key2: 48,
            socd_mode: SocdMode::LastInput,
        },
        AdvancedKeyRecord::KeyOverride {
            layer: 0,
            key1: 41,
            input_modifiers: 0x02,
            output_modifiers: 0x01,
            output_keycode: 53,
        },
    ];
    for c in cases {
        assert_eq!(AdvancedKeyRecord::from_bytes(&c.to_bytes()), c);
        assert!(validate_advanced_key_record(c, 1).is_ok());
    }

    // Invalid advanced key records rejected
    assert!(validate_advanced_key_record(cases[1], 0).is_err()); // slot 0 reserved
    assert!(validate_advanced_key_record(cases[1], 40).is_err()); // OOB slot
    assert!(validate_advanced_key_record(
        AdvancedKeyRecord::Socd {
            layer: 0,
            key1: 46,
            key2: 46,
            socd_mode: SocdMode::Neutral,
        },
        2
    )
    .is_err());
    assert!(validate_advanced_key_record(
        AdvancedKeyRecord::ModTap {
            layer: 0,
            key1: 45,
            output_keycode: 401, // Fn1 disallowed in ModTap
            hold_10ms: 20,
        },
        2
    )
    .is_err());

    // MacroBinding bounds
    assert!(MacroBinding {
        key: 0xFF,
        ..Default::default()
    }
    .is_empty());
    assert!(MacroBinding {
        key: 84,
        ..Default::default()
    }
    .is_empty());
    assert!(MacroBinding {
        key: 10,
        layer: 6,
        ..Default::default()
    }
    .is_empty());
    assert!(MacroBinding {
        key: 10,
        layer: 0,
        macro_index: 255,
        ..Default::default()
    }
    .is_empty());
    assert!(!MacroBinding {
        key: 10,
        layer: 0,
        macro_index: 19,
        stop_type: MacroStopType::RepeatCount,
        repeat_count: 5,
    }
    .is_empty());
}

#[test]
fn test_adversarial_profile_json_validation() {
    let mut snap = DeviceSnapshot::empty(ConnectionKind::Usb, "Rainy75 V2".into());
    for (l, slot) in snap.keymap.iter_mut().enumerate().take(LAYER_COUNT) {
        *slot = default_layer_keycodes(l as u8, false);
    }
    // Clear FW-only defaults on Layer 1 for v0.89 unlocked check where non-reserved
    for (idx, code) in snap.keymap[1].iter_mut().enumerate().take(KEY_COUNT_TOTAL) {
        if !is_firmware_reserved(1, idx, 89) && !rainy75_core::is_valid_keymap_output(*code) {
            *code = 1000;
        }
    }
    let json = Rainy75Client::export_profile_json(&snap).unwrap();
    let base: ExportedProfile = serde_json::from_str(&json).unwrap();
    assert!(Rainy75Client::validate_exported_profile(&base, 89).is_ok());

    // 1. Bad schema version
    let mut bad = base.clone();
    bad.schema_version = 99;
    assert!(Rainy75Client::validate_exported_profile(&bad, 89).is_err());

    // 2. Truncated layers
    let mut bad = base.clone();
    bad.keymap.pop();
    assert!(Rainy75Client::validate_exported_profile(&bad, 89).is_err());

    // 3. Malicious factory-reset keycode (319) injected on non-reserved key
    let mut bad = base.clone();
    bad.keymap[0][31] = 319;
    assert!(Rainy75Client::validate_exported_profile(&bad, 89).is_err());

    // 4. Invalid lighting mode (0 and 35)
    let mut bad = base.clone();
    bad.key_lighting.mode = 0;
    assert!(Rainy75Client::validate_exported_profile(&bad, 89).is_err());
    bad.key_lighting.mode = 35;
    assert!(Rainy75Client::validate_exported_profile(&bad, 89).is_err());

    // 5. Mismatched LED array length
    let mut bad = base.clone();
    bad.key_custom_rgb.pop();
    assert!(Rainy75Client::validate_exported_profile(&bad, 89).is_err());

    // 6. Malicious SOCD same-key record in advanced_keys
    let mut bad = base.clone();
    bad.advanced_keys[1] = AdvancedKeyRecord::Socd {
        layer: 0,
        key1: 32,
        key2: 32,
        socd_mode: SocdMode::LastInput,
    };
    assert!(Rainy75Client::validate_exported_profile(&bad, 89).is_err());

    // 7. Out-of-range macro binding key / layer / macro_index
    let mut bad = base.clone();
    bad.macro_bindings[0] = MacroBinding {
        key: 84,
        layer: 0,
        stop_type: MacroStopType::Once,
        macro_index: 0,
        repeat_count: 1,
    };
    assert!(Rainy75Client::validate_exported_profile(&bad, 89).is_err());

    let mut bad = base.clone();
    bad.macro_bindings[0] = MacroBinding {
        key: 10,
        layer: 6,
        stop_type: MacroStopType::Once,
        macro_index: 0,
        repeat_count: 1,
    };
    assert!(Rainy75Client::validate_exported_profile(&bad, 89).is_err());

    let mut bad = base.clone();
    bad.macro_bindings[0] = MacroBinding {
        key: 10,
        layer: 0,
        stop_type: MacroStopType::Once,
        macro_index: 20,
        repeat_count: 1,
    };
    assert!(Rainy75Client::validate_exported_profile(&bad, 89).is_err());

    // 8. Macro binding targeting a firmware-reserved key (Layer 1 key #26)
    let mut bad = base.clone();
    bad.macro_bindings[0] = MacroBinding {
        key: 26,
        layer: 1,
        stop_type: MacroStopType::Once,
        macro_index: 0,
        repeat_count: 1,
    };
    assert!(Rainy75Client::validate_exported_profile(&bad, 89).is_err());

    // 9. Valid active macro binding passes validation
    let mut good = base;
    good.macro_bindings[0] = MacroBinding {
        key: 13,
        layer: 0,
        stop_type: MacroStopType::Once,
        macro_index: 0,
        repeat_count: 1,
    };
    assert!(Rainy75Client::validate_exported_profile(&good, 89).is_ok());
}

#[test]
fn test_firmware_reserved_and_led_and_rgb565_invariants() {
    // Older FW v0.69 protects L0 F1 (1) and L3 numpad (23); v0.70+ unlocks them
    assert!(is_firmware_reserved(0, 1, 69));
    assert!(!is_firmware_reserved(0, 1, 70));
    assert!(is_firmware_reserved(3, 23, 69));
    assert!(!is_firmware_reserved(3, 23, 89));
    // Layer 1 module shortcuts remain protected on all versions
    assert!(is_firmware_reserved(1, 26, 89));
    assert!(is_firmware_reserved(1, 41, 89));

    // LED mapping covers 0..=45 and 47..=81, leaving 46 exclusively for Caps companion
    let mut seen = [false; LED_COUNT_KEYS];
    for ki in 0..KEY_COUNT_PHYSICAL {
        let li = key_index_to_light_index(ki).unwrap();
        assert!(!seen[li]);
        seen[li] = true;
    }
    assert!(!seen[46]); // Caps companion LED
    assert_eq!(seen.iter().filter(|&&x| x).count(), KEY_COUNT_PHYSICAL);

    // RGB565 quantization error bounded <= 8 per channel across sampled RGB cube
    for r in (0..=255).step_by(17) {
        for g in (0..=255).step_by(17) {
            for b in (0..=255).step_by(17) {
                let p = rgb888_to_rgb565(r as u8, g as u8, b as u8);
                let [rr, gg, bb] = rgb565_to_rgb888(p);
                assert!((rr as i16 - r as i16).abs() <= 8);
                assert!((gg as i16 - g as i16).abs() <= 4);
                assert!((bb as i16 - b as i16).abs() <= 8);
            }
        }
    }
}

#[test]
fn test_realtime_audio_spectrum_and_fx_engine_robustness() {
    use std::f32::consts::PI;

    let mut analyzer = AudioSpectrumAnalyzer::new();
    // 1. Silence produces zero energy
    let silent = analyzer.process_mono_samples(&[0.0; 1024], 48_000, 1.6, 0.5);
    assert!(silent.iter().all(|&b| b == 0.0));

    // 2. Pure 1100 Hz sine excites mid-high bands (band 8 = 1100 Hz) significantly more than 60 Hz
    let sine: Vec<f32> = (0..1024)
        .map(|i| (2.0 * PI * 1100.0 * i as f32 / 48_000.0).sin() * 0.8)
        .collect();
    let bands = analyzer.process_mono_samples(&sine, 48_000, 1.6, 0.2);
    assert!(bands[8] > 0.35, "1100 Hz band should activate: {:?}", bands);
    assert!(
        bands[8] > bands[0] * 2.0,
        "1100 Hz band should exceed 60 Hz sub-bass: {:?}",
        bands
    );

    // 3. Adversarial NaN / Inf / empty inputs never panic or produce NaN
    let hostile = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e30, -1e30];
    let after_hostile = analyzer.process_mono_samples(&hostile, 0, f32::NAN, f32::INFINITY);
    assert!(after_hostile
        .iter()
        .all(|b| b.is_finite() && (0.0..=1.0).contains(b)));

    let decayed = analyzer.process_mono_samples(&[], 48_000, 1.6, 0.5);
    assert!(decayed
        .iter()
        .all(|b| b.is_finite() && (0.0..=1.0).contains(b)));

    // 4. RealtimeFxEngine: all modes/palettes enforce Caps LED parity (#45 == #46) and brightness cap
    let mut engine = RealtimeFxEngine::new();
    for palette in AudioPalette::ALL {
        for mode in [RealtimeFxMode::MusicSpectrum, RealtimeFxMode::MusicPulse] {
            let cfg = RealtimeFxConfig {
                mode,
                palette,
                sensitivity: f32::NAN,
                smoothing: 99.0,
                brightness: 255, // over hardware cap 240 -> sanitized
            };
            let frame = engine.render_audio(&cfg, &bands, f32::NAN);
            assert_eq!(frame.len(), LED_COUNT_KEYS);
            assert_eq!(frame[45], frame[46], "Caps companion LED must mirror #45");
            assert!(frame.iter().any(|&rgb| rgb != [0, 0, 0]));
        }
    }

    // Brightness 0 yields black frame
    let dark_cfg = RealtimeFxConfig {
        mode: RealtimeFxMode::MusicSpectrum,
        brightness: 0,
        ..Default::default()
    };
    let dark_frame = engine.render_audio(&dark_cfg, &[1.0; SPECTRUM_BANDS], 0.033);
    assert!(dark_frame.iter().all(|&rgb| rgb == [0, 0, 0]));

    // 5. Screen Ambilight maps solid screen colors cleanly and mirrors Caps LED
    engine.reset();
    let amb_cfg = RealtimeFxConfig {
        mode: RealtimeFxMode::ScreenAmbilight,
        smoothing: 0.0,
        brightness: 240,
        sensitivity: 1.5,
        ..Default::default()
    };
    let red_screen = [[240u8, 20, 30]; SCREEN_GRID_LEN];
    let amb_frame = engine.render_ambilight(&amb_cfg, &red_screen);
    assert_eq!(amb_frame[45], amb_frame[46]);
    assert!(amb_frame[0][0] > 200 && amb_frame[0][1] < 40);
}
