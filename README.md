# Rainy75-RS

使用纯 Rust（`iced 0.13` + Windows 原生 Overlapped HID + 系统托盘）重构的 **WOB Rainy75 V2（RainyRT）** 桌面端驱动。单文件 `~8.2 MB`，零 Electron / WebView 运行时开销，事件驱动零空闲重绘（托盘静默内存 ~25 MB、CPU ~0%）。

## 项目结构

- `crates/rainy75-core`：Rainy75 V2 完整私有 HID 协议库与 Windows 原生 HID 传输层
  - 支持 **USB 有线（`0x36B0:0x3075`）** 与 **2.4G 无线接收器（`0x36B0:0x3071`）**，匹配 `UsagePage 0xFF60 / Usage 0x61` 及 256 字节 Report 0
  - 完整实现 2.4G 在线检测（`0x65`）、转发会话（`0x93`）、无线节流间隔（10ms / 50ms / 100ms）、写事务保护（`0xF7`）与 `SUM16` 校验
  - 内置只读命令行工具：`rainy75-probe`（硬件快照诊断）、`rainy75-stress`（实机全只读冒烟/压测/并发测试）
  - 内置单元测试与 20,000 次畸形帧模糊测试（`crates/rainy75-core/tests/robustness_and_fuzz.rs`）
- `crates/rainy75-gui`：纯 Rust 原生桌面客户端与 Windows 系统托盘
  - **按键映射**：81 键可视化键盘画布 + 3 项旋钮控制 + 6 层切换 + 分类/搜索键码选择 + 固件保留位保护 + 单键/整层恢复默认
  - **高级按键**：40 组槽位管理（MT 轻按/长按、TGL 切换保持、SOCD 冲突控制、修饰键覆写）
  - **灯光控制**：34 种内置主背光灯效、HSV/亮度（0–240）/速度/方向/多彩、实时硬件灯效预览（`0x3F`）、单键自定义静态 RGB（连续 LED 合并写入，自动同步 Caps 双灯 #45/#46）、可选 7×7 点阵灯板支持
  - **宏编辑器**：20 组全局宏（6556B 动作池，最多 1311 步）与 40 组按键宏绑定（5 种触发/停止模式）
  - **配置方案**：4 组板载配置切换、扩展槽位启用、异步 JSON 导入与导出（导入前全量校验防半写入）
  - **系统与托盘设置**：1K/2K/4K/8K 回报率、按下/抬起防抖、浅/深休眠、实时电量/电压与统计、Win 锁 / Mac 模式、恢复出厂设置、深浅主题、最小化到托盘与 Windows 开机自启（配置持久化至 `%APPDATA%\Rainy75-RS\prefs.json`）

> 注：按规划首版不包含固件升级（OTA / Bootloader）功能。

## 换机开发与编译指南（Windows）

### 方式 A：新电脑已安装 Visual Studio Build Tools（MSVC 工具链，推荐）
```powershell
git clone <你的仓库地址>
cd rainy75-rs
cargo test -p rainy75-core
cargo run -p rainy75-gui
# 或一键打包 Release 至 dist\Rainy75-RS.exe
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

### 方式 B：新电脑未装 Visual Studio（纯 Rustup 免 MSVC 方案）
```powershell
# 1. 安装 GNU 宿主工具链与 gnullvm 目标（中国大陆可用 https://rsproxy.cn 镜像）
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal
rustup default stable-x86_64-pc-windows-gnu
rustup target add x86_64-pc-windows-gnullvm
rustup component add rust-mingw-x86_64-pc-windows-gnullvm

# 2. 一键测试并构建 Release（自动适配非 ASCII 路径与 rust-lld 链接）
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

## 常用开发与测试命令

```powershell
# 运行单元测试 + 20,000 次畸形帧模糊测试（纯内存，不依赖硬件）
cargo test -p rainy75-core

# 只读探测已连接的 Rainy75 V2 硬件状态
cargo run -p rainy75-core --bin rainy75-probe

# 运行 7 项实机全只读冒烟/压测/并发测试（零 Flash 写入）
cargo run -p rainy75-core --bin rainy75-stress

# 使用超轻量 CPU 渲染（~33 MB 内存）启动 GUI
$env:ICED_BACKEND = "tiny-skia"
.\dist\Rainy75-RS.exe
```
