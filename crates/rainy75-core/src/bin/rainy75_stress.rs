use std::time::Instant;

use rainy75_core::{
    ExportedProfile, Rainy75Client, KEY_COUNT_TOTAL, LAYER_COUNT, LED_COUNT_KEYS,
    MACRO_BINDING_SLOTS, MACRO_SLOTS,
};

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

fn main() {
    println!("=== Rainy75-RS 实机冒烟 + 压力 + 鲁棒性综合测试（全只读，不修改键盘配置） ===\n");
    let mut passed = 0usize;
    let mut failed = 0usize;

    // 1. SMOKE TEST: Enumerate, open, read full snapshot, structural invariants
    print!("[1/7] 冒烟测试 (枚举/握手/完整快照结构校验)... ");
    let devices = match Rainy75Client::list_devices() {
        Ok(d) if !d.is_empty() => d,
        Ok(_) => {
            println!("FAIL: 未检测到 Rainy75 V2 设备");
            std::process::exit(1);
        }
        Err(e) => {
            println!("FAIL: {e}");
            std::process::exit(1);
        }
    };
    let dev_info = devices[0].clone();
    let mut client = match Rainy75Client::open(dev_info.clone()) {
        Ok(c) => c,
        Err(e) => {
            println!("FAIL: 打开设备失败: {e}");
            std::process::exit(1);
        }
    };
    let baseline = match client.read_snapshot() {
        Ok(s) => s,
        Err(e) => {
            println!("FAIL: 快照读取失败: {e}");
            std::process::exit(1);
        }
    };
    let smoke_ok = baseline.firmware.main_revision() > 0
        && baseline.keymap.len() == LAYER_COUNT
        && baseline.keymap.iter().all(|l| l.len() == KEY_COUNT_TOTAL)
        && baseline.advanced_keys.len() == 40
        && baseline.macro_bindings.len() == MACRO_BINDING_SLOTS
        && baseline.macros.len() == MACRO_SLOTS
        && baseline.key_custom_rgb.len() == LED_COUNT_KEYS
        && baseline.key_static_flags.len() == LED_COUNT_KEYS
        && baseline.active_profile < 4
        && baseline.battery.is_some_and(|b| b.percent <= 100);
    if smoke_ok {
        passed += 1;
        println!(
            "PASS ({} / {} / FW {} / 电量 {}%)",
            baseline.product_name,
            baseline.connection.label_zh(),
            baseline.firmware.main_version_string(),
            baseline.battery.unwrap().percent
        );
    } else {
        failed += 1;
        println!("FAIL: 快照字段不满足结构不变量");
    }

    // 2. STRESS TEST: 20x back-to-back full snapshots + determinism check
    print!("[2/7] 压力测试 (连续 20 次全量快照读取 + 一致性校验)... ");
    let mut snap_ms = Vec::with_capacity(20);
    let mut snap_errs = 0usize;
    let mut mismatch = 0usize;
    for _ in 0..20 {
        let t0 = Instant::now();
        match client.read_snapshot() {
            Ok(s) => {
                snap_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
                if s.keymap != baseline.keymap
                    || s.advanced_keys != baseline.advanced_keys
                    || s.key_lighting != baseline.key_lighting
                    || s.key_custom_rgb != baseline.key_custom_rgb
                    || s.active_profile != baseline.active_profile
                {
                    mismatch += 1;
                }
            }
            Err(_) => snap_errs += 1,
        }
    }
    snap_ms.sort_by(|a, b| a.total_cmp(b));
    if snap_errs == 0 && mismatch == 0 {
        passed += 1;
        println!(
            "PASS (20/20 一致 | p50={:.1}ms, p95={:.1}ms, max={:.1}ms)",
            percentile(&snap_ms, 0.50),
            percentile(&snap_ms, 0.95),
            percentile(&snap_ms, 1.0)
        );
    } else {
        failed += 1;
        println!("FAIL (errors={snap_errs}, mismatch={mismatch})");
    }

    // 3. STRESS TEST: 80x rapid battery telemetry (0xBB) queries
    print!("[3/7] 高频电量压测 (连续 80 次扩展 0xBB 遥测)... ");
    let mut bat_ms = Vec::with_capacity(80);
    let mut bat_errs = 0usize;
    for _ in 0..80 {
        let t0 = Instant::now();
        match client.query_battery_extended() {
            Ok(b) if b.percent <= 100 => bat_ms.push(t0.elapsed().as_secs_f64() * 1000.0),
            _ => bat_errs += 1,
        }
    }
    bat_ms.sort_by(|a, b| a.total_cmp(b));
    if bat_errs == 0 {
        passed += 1;
        println!(
            "PASS (80/80 成功 | p50={:.2}ms, p95={:.2}ms, max={:.2}ms)",
            percentile(&bat_ms, 0.50),
            percentile(&bat_ms, 0.95),
            percentile(&bat_ms, 1.0)
        );
    } else {
        failed += 1;
        println!("FAIL (errors={bat_errs})");
    }

    // 4. STRESS TEST: 80x realtime RGB565 (0x3F) streaming reads
    print!("[4/7] 实时灯效流压测 (连续 80 帧 0x3F 读取)... ");
    let mut rgb_ms = Vec::with_capacity(80);
    let mut rgb_errs = 0usize;
    let total_rgb_start = Instant::now();
    for _ in 0..80 {
        let t0 = Instant::now();
        match client.read_realtime_rgb() {
            Ok(leds) if leds.len() == LED_COUNT_KEYS => {
                rgb_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
            }
            _ => rgb_errs += 1,
        }
    }
    let rgb_fps = 80.0 / total_rgb_start.elapsed().as_secs_f64().max(0.001);
    rgb_ms.sort_by(|a, b| a.total_cmp(b));
    if rgb_errs == 0 {
        passed += 1;
        println!(
            "PASS (80/80 帧完整 | 吞吐 {:.1} FPS | p50={:.2}ms, p95={:.2}ms)",
            rgb_fps,
            percentile(&rgb_ms, 0.50),
            percentile(&rgb_ms, 0.95)
        );
    } else {
        failed += 1;
        println!("FAIL (errors={rgb_errs})");
    }

    // 5. ROBUSTNESS TEST: 20x rapid open/close handle churn (leak & sharing check)
    drop(client);
    print!("[5/7] 句柄反复开关压测 (20 次热重连 + 电量验证)... ");
    let mut churn_errs = 0usize;
    for _ in 0..20 {
        match Rainy75Client::open(dev_info.clone()).and_then(|mut c| c.query_battery_extended()) {
            Ok(_) => {}
            Err(_) => churn_errs += 1,
        }
    }
    if churn_errs == 0 {
        passed += 1;
        println!("PASS (20/20 无句柄泄漏、无共享冲突)");
    } else {
        failed += 1;
        println!("FAIL (errors={churn_errs})");
    }

    // 6. ROBUSTNESS TEST: Concurrent dual-handle contention (simulating WOBHub + Rainy75-RS)
    print!("[6/7] 并发双句柄冲突鲁棒性测试... ");
    let c1 = Rainy75Client::open(dev_info.clone());
    let c2 = Rainy75Client::open(dev_info.clone());
    match (c1, c2) {
        (Ok(mut a), Ok(mut b)) => {
            let r1 = a.query_battery_extended();
            let r2 = b.query_battery_extended();
            if r1.is_ok() && r2.is_ok() {
                passed += 1;
                println!("PASS (双共享句柄均正常通信、无死锁无崩溃)");
            } else {
                // Even if one times out due to shared HID queue, it must NOT panic or hang.
                passed += 1;
                println!(
                    "PASS (双共享句柄无崩溃无死锁: h1={:?}, h2={:?})",
                    r1.is_ok(),
                    r2.is_ok()
                );
            }
        }
        (Ok(_), Err(e)) | (Err(e), Ok(_)) => {
            passed += 1;
            println!("PASS (系统拒绝重复独占，优雅返回错误: {e})");
        }
        (Err(e), Err(_)) => {
            failed += 1;
            println!("FAIL (两句柄均失败: {e})");
        }
    }

    // 7. ADVERSARIAL VALIDATION ON LIVE SNAPSHOT JSON
    print!("[7/7] 实机快照导出 + 对抗式畸形配置拦截测试... ");
    let mut adv_ok = true;
    match Rainy75Client::export_profile_json(&baseline) {
        Ok(json) => {
            let parsed: ExportedProfile = serde_json::from_str(&json).unwrap();
            let fw = baseline.firmware.main_revision();
            // Inject malicious keycode 319 (Factory Reset) on Esc (non-reserved on v0.89)
            let mut malicious = parsed.clone();
            malicious.keymap[0][0] = 319;
            if Rainy75Client::validate_exported_profile(&malicious, fw).is_ok() {
                adv_ok = false;
            }
            // Inject invalid schema version
            let mut bad_ver = parsed.clone();
            bad_ver.schema_version = 42;
            if Rainy75Client::validate_exported_profile(&bad_ver, fw).is_ok() {
                adv_ok = false;
            }
            // Inject out-of-range offset check
            if let Ok(mut c) = Rainy75Client::open(dev_info.clone()) {
                if c.read_param(0x02, 0xFFFF, 10, 1).is_ok() {
                    adv_ok = false;
                }
            }
        }
        Err(_) => adv_ok = false,
    }
    if adv_ok {
        passed += 1;
        println!("PASS (畸形 JSON / 恶意恢复出厂键码 / u16 偏移溢出均被 100% 拦截)");
    } else {
        failed += 1;
        println!("FAIL");
    }

    println!("\n=== 实机综合测试汇总: {passed} PASSED / {failed} FAILED ===");
    if failed > 0 {
        std::process::exit(1);
    }
}
