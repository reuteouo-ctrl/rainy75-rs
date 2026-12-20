use rainy75_core::device::format_system_summary;
use rainy75_core::{keycode_short_label, Rainy75Client, KEY_LIGHTING_EFFECTS};

fn main() {
    println!("=== WOB Rainy75 V2 Rust HID Probe (只读检测) ===");
    match Rainy75Client::list_devices() {
        Ok(list) if list.is_empty() => {
            eprintln!("未检测到 Rainy75 V2 设备（VID 0x36B0, PID 0x3075/0x3071, UP 0xFF60:0x61）");
            std::process::exit(1);
        }
        Ok(list) => {
            for (i, d) in list.iter().enumerate() {
                println!(
                    "[{}] {} | VID=0x{:04X} PID=0x{:04X} | 模式={}",
                    i,
                    d.product_name,
                    d.vendor_id,
                    d.product_id,
                    d.kind.label_zh()
                );
            }
            let first = list.into_iter().next().unwrap();
            let mut client = match Rainy75Client::open(first) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("打开设备失败: {e}");
                    std::process::exit(1);
                }
            };
            match client.read_snapshot() {
                Ok(snap) => {
                    println!("\n--- 连接成功，完整快照读取完毕 ---");
                    println!("设备名称  : {}", snap.product_name);
                    println!("连接方式  : {}", snap.connection.label_zh());
                    println!("主控固件  : {}", snap.firmware.main_version_string());
                    if let Some(rv) = snap.firmware.receiver_version_string() {
                        println!("接收器固件: {rv}");
                    }
                    if let Some(iv) = snap.firmware.ips_version_string() {
                        println!("IPS 固件  : {iv}");
                    }
                    if let Some(b) = snap.battery {
                        println!(
                            "电池状态  : {}% ({}){}",
                            b.percent,
                            b.charge_state.label_zh(),
                            b.voltage_mv
                                .map(|v| format!(" / {v} mV"))
                                .unwrap_or_default()
                        );
                    }
                    println!(
                        "当前配置  : Profile {} (扩展配置 P3={}, P4={})",
                        snap.active_profile + 1,
                        snap.extra_profiles_enabled[0],
                        snap.extra_profiles_enabled[1]
                    );
                    println!(
                        "系统参数  : {}",
                        format_system_summary(&snap.system, &snap.firmware)
                    );
                    println!(
                        "累计统计  : 按键 {} 次 | 运行 {} 秒",
                        snap.system.total_key_presses, snap.system.total_runtime_secs
                    );

                    let fx_name = KEY_LIGHTING_EFFECTS
                        .iter()
                        .find(|e| e.id == snap.key_lighting.mode)
                        .map(|e| e.name_zh)
                        .unwrap_or("未知");
                    let static_cnt = snap.key_static_flags.iter().filter(|&&b| b).count();
                    println!(
                        "主背光灯效: {} | #{} {} | H={} S={} V={}/240 速度={} 方向={} 多彩={} | 单键静态数={}",
                        if snap.key_lighting.enabled { "开" } else { "关" },
                        snap.key_lighting.mode,
                        fx_name,
                        snap.key_lighting.hue,
                        snap.key_lighting.saturation,
                        snap.key_lighting.brightness,
                        snap.key_lighting.speed,
                        snap.key_lighting.direction,
                        snap.key_lighting.color_mode,
                        static_cnt
                    );

                    let active_adv = snap
                        .advanced_keys
                        .iter()
                        .enumerate()
                        .filter(|(_, r)| !matches!(r, rainy75_core::AdvancedKeyRecord::Disabled))
                        .count();
                    let active_macros =
                        snap.macros.iter().filter(|m| !m.actions.is_empty()).count();
                    let active_bindings =
                        snap.macro_bindings.iter().filter(|b| !b.is_empty()).count();
                    println!(
                        "高级键/宏 : 已配置高级键 {} 项 | 已定义宏 {} 组（共 {} 动作）| 宏绑定 {} 项",
                        active_adv,
                        active_macros,
                        snap.total_macro_actions(),
                        active_bindings
                    );

                    let l0_preview: Vec<String> = snap.keymap[0][..15]
                        .iter()
                        .map(|&c| keycode_short_label(c))
                        .collect();
                    println!("Layer 0 首行: {}", l0_preview.join(" | "));
                    let knob_preview: Vec<String> = snap.keymap[0][81..84]
                        .iter()
                        .map(|&c| keycode_short_label(c))
                        .collect();
                    println!("旋钮 (按/右/左): {}", knob_preview.join(" / "));
                }
                Err(e) => {
                    eprintln!("读取设备快照失败: {e}");
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("枚举 HID 设备失败: {e}");
            std::process::exit(1);
        }
    }
}
