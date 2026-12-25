<div align="center">

# Rainy75-RS

**纯 Rust 原生重构的 WOB Rainy75 V2（`RainyRT`）桌面端驱动与 HID 协议库**

[![CI](https://github.com/reuteouo-ctrl/rainy75-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/reuteouo-ctrl/rainy75-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021%20Edition-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows%20x64-0078D6.svg?logo=windows)](https://github.com/reuteouo-ctrl/rainy75-rs/releases)

[下载与使用](#下载与使用) · [功能特性](#功能特性) · [实测性能对比](#实测性能对比) · [架构与协议文档](#文档与架构) · [常用命令](#常用开发与测试命令) · [安全说明](#外设安全保障)

</div>

---

## 简介

`Rainy75-RS` 使用纯 Rust（[`iced 0.13`](https://github.com/iced-rs/iced) + Windows 原生 Overlapped HID + 系统托盘）完整替代官方 Electron 桌面端驱动（WOBHub）。单文件体积仅 **~8.2 MB**，无 Chromium / WebView2 依赖，采用纯事件驱动架构实现**托盘常驻 ~25 MB 内存、0.0% 静默 CPU**。

## 下载与使用

1. 前往 [GitHub Releases](https://github.com/reuteouo-ctrl/rainy75-rs/releases) 下载最新版本的 `Rainy75-RS.exe`（可对照 `SHA256SUMS.txt` 校验文件完整性）。
2. 运行前请先完全退出官方 WOBHub（避免占用同一 HID 通信接口），通过 USB 有线或 2.4G 接收器连接 Rainy75 V2 后直接双击运行，无需安装。
3. 常用启动选项：
   - 静默启动到系统托盘：`.\Rainy75-RS.exe --minimized`
   - 启用超轻量 CPU 渲染（~33 MB 内存）：`$env:ICED_BACKEND = "tiny-skia"; .\Rainy75-RS.exe`

## 功能特性

- **双模原生 HID 通信与热插拔重连**（`crates/rainy75-core`）
  - 原生支持 **USB 有线（`0x36B0:0x3075`）** 与 **2.4G 无线接收器（`0x36B0:0x3071`）**，精准匹配 `UsagePage 0xFF60 / Usage 0x61` 及 256 字节 Report 0，支持拔插、休眠唤醒与模式切换重启后的自动重连。
  - 完整实现 2.4G 在线检测（`0x65`）、转发会话（`0x93`）、无线节流间隔（10 / 50 / 100 ms）、`0xF7` 矩阵扫描写事务保护与 `transport_barrier` 防错位锁。
- **按键映射与 6 层管理**
  - 基于 `canvas::Cache` 硬件缓存的 81 键可视化键盘画布 + 3 项旋钮事件（按压 / 正转 / 反转），Layer 0–5 切换，10 分类 + 中英文搜索键码选择器，自动保护固件保留位。
- **高级按键（40 组槽位）**
  - 支持 **MT（轻按/长按）**、**TGL（切换保持）**、**SOCD（5 种冲突优先级）**、**修饰键覆写**（槽位 0 保留为固件旋钮长按），内置可视化画布直接点选触发键 1 与 SOCD 配对键 2。
- **灯光控制、实时预览与 USB 氛围灯引擎**
  - 34 种内置主背光灯效、HSV / 亮度（`0–240`）/ 速度 / 方向 / 多彩控制。
  - 支持 **`0x3F` 实时硬件灯效预览**（隐藏至托盘自动停止轮询）、**单键静态自定义 RGB**（连续 LED 合并批量写入，自动同步 Caps `#45/#46` 双指示灯）及可选 **7×7 点阵灯板**。
  - 支持 **USB `0x0C` 易失性 RAM 实时氛围灯（~30 FPS，零 Flash 损耗）**：Windows 原生 WASAPI 回环音频频谱律动 / 能量脉冲（4 套配色）与 GDI 屏幕拾色氛围灯，托盘后台仍可保持律动，关闭约 1.2 秒后固件自动恢复原有灯效。
- **宏编辑器、实时按键测试与板载配置**
  - 20 组全局宏（6,556 字节共享动作池，上限 1,311 步，安全顺序写入）与 40 组宏绑定（5 种触发/停止模式）；支持**实时键盘录制**（真实按键间隔 / 固定延迟、去重连发、停止自动补全抬起）、**单步延迟行内编辑**及画布点选绑定键。
  - 内置纯本地**实时按键矩阵测试页**（零 HID 写入，离线可用），实时高亮触发键位、统计全键无冲（NKRO）峰值与单键计数。
  - 4 组板载配置切换、P3/P4 扩展槽位开关、异步 JSON 导出与导入（导入前全量校验防半写入）。
- **系统参数与 Windows 托盘常驻**
  - 1K / 2K / 4K / 8K 回报率、全键及**单键独立按下/抬起防抖（`0x41`/`0x42`）**、浅/深休眠、扩展电量/电压（`mV`）与累计按键/运行统计、Win 锁 / Mac 模式、二次确认恢复出厂设置。
  - 系统托盘实时电量与配置提示、右键快切配置、深浅主题、关闭最小化到托盘与开机静默自启（`--minimized`）。

> 注：为保证外设安全，首版刻意不包含固件刷写（OTA / Bootloader）功能。

## 实测性能对比

在 Windows 11 实机连接 Rainy75 V2（USB 固件 `v0.89`）的同机实测结果：

| 运行模式 | 磁盘体积 | 进程数 | 首窗耗时 | 物理内存 (WS) | 私有内存 (Private) | 静默 CPU |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| 官方 WOBHub 2.0.15 (Electron) | 346.17 MB（76 文件） | 4 | 506 ms | 457.0 MB | 571.4 MB | 22.40% |
| **Rainy75-RS (`wgpu` 默认)** | **8.23 MB（单文件）** | **1** | 360 ms | 169.1 MB | 206.2 MB | **0.00%** |
| **Rainy75-RS (`tiny-skia` 轻量)** | **8.23 MB（单文件）** | **1** | **50 ms** | **32.9 MB** | **16.4 MB** | **0.78%** |
| **Rainy75-RS 托盘常驻 (`--minimized`)** | **8.23 MB（单文件）** | **1** | **50 ms** | **24.7 MB** | **14.0 MB** | **0.00%** |

- 全量硬件快照读取（6 层键位 + 40 高级键 + 20 宏 + 82 颗单键 RGB + 系统参数 + 扩展电量）：**`p50 = 60.0 ms`**（实机连续 20 次 100% 一致，抖动 `< 0.1 ms`）。
- `0x3F` 实时 RGB565 帧读取吞吐：**`500.1 FPS`**（`p50 = 2.00 ms`）。

## 文档与架构

- [docs/PROTOCOL.md](docs/PROTOCOL.md) — WOB Rainy75 V2 (`RainyRT`) 完整 HID 帧协议、寄存器表与 2.4G 事务规范
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — 双 Crate 架构图、事件驱动零空转设计与安全边界说明
- [CONTRIBUTING.md](CONTRIBUTING.md) — 贡献流程与外设安全开发规范
- [CHANGELOG.md](CHANGELOG.md) — 版本变更记录
- [SECURITY.md](SECURITY.md) — 内存安全与外设安全策略

## 常用开发与测试命令

```powershell
# 代码格式化与 Clippy 静态检查
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# 运行单元测试 + 20,000 次畸形帧模糊测试（纯内存，不依赖硬件）
cargo test -p rainy75-core

# 只读探测已连接的 Rainy75 V2 硬件状态
cargo run -p rainy75-core --bin rainy75-probe

# 运行 7 项实机全只读冒烟/压测/并发测试（零 Flash 写入）
cargo run -p rainy75-core --bin rainy75-stress

# 启动桌面端 GUI（可选使用超轻量 CPU 渲染 ~33 MB 内存）
cargo run -p rainy75-gui
# $env:ICED_BACKEND = "tiny-skia"; .\dist\Rainy75-RS.exe
```

## 外设安全保障

- 所有自动化测试与实机压测工具（`rainy75-probe` / `rainy75-stress`）均严格**只读**，绝不向真实键盘发送写入、扫描暂停或重置指令。
- 所有写事务均经过全量输入校验与 `transport_barrier` 超时锁定保护；详见 [SECURITY.md](SECURITY.md)。

## License

本项目基于 [MIT License](LICENSE) 开源。本项目为社区独立开发的开源驱动，与 WOBKEY 官方无隶属关系。
