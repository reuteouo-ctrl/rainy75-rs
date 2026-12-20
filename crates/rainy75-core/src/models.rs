use serde::{Deserialize, Serialize};

use crate::protocol::{
    format_fw_version, ADVANCED_KEY_SLOTS, KEY_COUNT_PHYSICAL, KEY_COUNT_TOTAL, LAYER_COUNT,
    LED_COUNT_KEYS, MACRO_BINDING_SLOTS, MACRO_SLOTS, MATRIX_LED_COUNT,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionKind {
    Usb,
    Receiver24G,
}

impl ConnectionKind {
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Usb => "USB 有线",
            Self::Receiver24G => "2.4G 无线",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HidDeviceInfo {
    pub path: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub kind: ConnectionKind,
    pub product_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChargeState {
    NotCharging,
    Complete,
    Charging,
    Unknown(u8),
}

impl ChargeState {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::NotCharging,
            1 => Self::Complete,
            2 => Self::Charging,
            other => Self::Unknown(other),
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::NotCharging => "未充电",
            Self::Complete => "已充满",
            Self::Charging => "充电中",
            Self::Unknown(_) => "未知",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatteryInfo {
    pub percent: u8,
    pub charge_state: ChargeState,
    pub voltage_mv: Option<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TopRightModule {
    None,
    IpsScreen,
    LedMatrix7x7,
    Unknown(u8),
}

impl TopRightModule {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::None,
            1 => Self::IpsScreen,
            2 => Self::LedMatrix7x7,
            other => Self::Unknown(other),
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::None => "标准版（无副屏/点阵）",
            Self::IpsScreen => "IPS 彩屏模块",
            Self::LedMatrix7x7 => "7×7 点阵灯板模块",
            Self::Unknown(_) => "未知模块",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PollingRate {
    Hz8000 = 0,
    Hz4000 = 1,
    Hz2000 = 2,
    Hz1000 = 3,
}

impl PollingRate {
    pub const ALL: [PollingRate; 4] = [
        PollingRate::Hz8000,
        PollingRate::Hz4000,
        PollingRate::Hz2000,
        PollingRate::Hz1000,
    ];

    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::Hz8000,
            1 => Self::Hz4000,
            2 => Self::Hz2000,
            _ => Self::Hz1000,
        }
    }

    pub fn hz(self) -> u16 {
        match self {
            Self::Hz8000 => 8000,
            Self::Hz4000 => 4000,
            Self::Hz2000 => 2000,
            Self::Hz1000 => 1000,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Hz8000 => "8000 Hz（极速）",
            Self::Hz4000 => "4000 Hz（超高速）",
            Self::Hz2000 => "2000 Hz（高速）",
            Self::Hz1000 => "1000 Hz（标准）",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LightingConfig {
    pub enabled: bool,
    pub mode: u8,       // 1..=34 for keys, 1..=11 for matrix
    pub hue: u8,        // 0..=255
    pub saturation: u8, // 0..=255
    pub brightness: u8, // 0..=240
    pub speed: u8,      // 0..=255
    pub direction: u8,  // 0 or 1
    pub reserved: u8,   // preserve byte 6
    pub color_mode: u8, // 0 = custom HSV, 1 = multicolor/rainbow
}

impl Default for LightingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: 17, // Blossom
            hue: 144,
            saturation: 255,
            brightness: 240,
            speed: 120,
            direction: 1,
            reserved: 0,
            color_mode: 1,
        }
    }
}

impl LightingConfig {
    pub fn from_bytes(b: &[u8]) -> Self {
        if b.len() < 8 {
            return Self::default();
        }
        Self {
            enabled: (b[0] & 0x03) != 0,
            mode: (b[0] >> 2).max(1),
            hue: b[1],
            saturation: b[2],
            brightness: b[3].min(240),
            speed: b[4],
            direction: b[5] & 0x01,
            reserved: b[6],
            color_mode: b[7] & 0x01,
        }
    }

    pub fn to_bytes(self) -> [u8; 8] {
        let packed = ((self.mode & 0x3F) << 2) | if self.enabled { 1 } else { 0 };
        [
            packed,
            self.hue,
            self.saturation,
            self.brightness.min(240),
            self.speed,
            self.direction & 0x01,
            self.reserved,
            self.color_mode & 0x01,
        ]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EffectDescriptor {
    pub id: u8,
    pub name_zh: &'static str,
    pub family_zh: &'static str,
}

pub const KEY_LIGHTING_EFFECTS: [EffectDescriptor; 34] = [
    EffectDescriptor {
        id: 1,
        name_zh: "呼吸",
        family_zh: "单色系",
    },
    EffectDescriptor {
        id: 2,
        name_zh: "常亮浪潮",
        family_zh: "单色系",
    },
    EffectDescriptor {
        id: 3,
        name_zh: "黑夜浪潮",
        family_zh: "单色系",
    },
    EffectDescriptor {
        id: 4,
        name_zh: "常亮风车",
        family_zh: "单色系",
    },
    EffectDescriptor {
        id: 5,
        name_zh: "黑夜风车",
        family_zh: "单色系",
    },
    EffectDescriptor {
        id: 6,
        name_zh: "浓淡漩涡",
        family_zh: "单色系",
    },
    EffectDescriptor {
        id: 7,
        name_zh: "明暗漩涡",
        family_zh: "单色系",
    },
    EffectDescriptor {
        id: 8,
        name_zh: "色相轮转",
        family_zh: "彩虹系",
    },
    EffectDescriptor {
        id: 9,
        name_zh: "彩虹横流",
        family_zh: "彩虹系",
    },
    EffectDescriptor {
        id: 10,
        name_zh: "彩虹倾泻",
        family_zh: "彩虹系",
    },
    EffectDescriptor {
        id: 11,
        name_zh: "箭羽流光",
        family_zh: "彩虹系",
    },
    EffectDescriptor {
        id: 12,
        name_zh: "彩虹归心",
        family_zh: "彩虹系",
    },
    EffectDescriptor {
        id: 13,
        name_zh: "双虹聚心",
        family_zh: "彩虹系",
    },
    EffectDescriptor {
        id: 14,
        name_zh: "彩虹风车",
        family_zh: "彩虹系",
    },
    EffectDescriptor {
        id: 15,
        name_zh: "彩虹漩涡",
        family_zh: "彩虹系",
    },
    EffectDescriptor {
        id: 16,
        name_zh: "双生风车",
        family_zh: "彩虹系",
    },
    EffectDescriptor {
        id: 17,
        name_zh: "繁花盛开",
        family_zh: "彩虹系",
    },
    EffectDescriptor {
        id: 18,
        name_zh: "星雨慢闪",
        family_zh: "灵动系",
    },
    EffectDescriptor {
        id: 19,
        name_zh: "彩豆雨落",
        family_zh: "灵动系",
    },
    EffectDescriptor {
        id: 20,
        name_zh: "色相摇摆",
        family_zh: "灵动系",
    },
    EffectDescriptor {
        id: 21,
        name_zh: "色相波涛",
        family_zh: "灵动系",
    },
    EffectDescriptor {
        id: 22,
        name_zh: "像素落雨",
        family_zh: "灵动系",
    },
    EffectDescriptor {
        id: 23,
        name_zh: "逐点流光",
        family_zh: "灵动系",
    },
    EffectDescriptor {
        id: 24,
        name_zh: "分形脉冲",
        family_zh: "灵动系",
    },
    EffectDescriptor {
        id: 25,
        name_zh: "热力键图",
        family_zh: "游戏系",
    },
    EffectDescriptor {
        id: 26,
        name_zh: "弹无虚发",
        family_zh: "游戏系",
    },
    EffectDescriptor {
        id: 27,
        name_zh: "指尖微光",
        family_zh: "响应系",
    },
    EffectDescriptor {
        id: 28,
        name_zh: "一触即发",
        family_zh: "响应系",
    },
    EffectDescriptor {
        id: 29,
        name_zh: "十字追光",
        family_zh: "响应系",
    },
    EffectDescriptor {
        id: 30,
        name_zh: "彩浪飞溅",
        family_zh: "响应系",
    },
    EffectDescriptor {
        id: 31,
        name_zh: "繁星点点",
        family_zh: "星光系",
    },
    EffectDescriptor {
        id: 32,
        name_zh: "双色星语",
        family_zh: "星光系",
    },
    EffectDescriptor {
        id: 33,
        name_zh: "常亮星语",
        family_zh: "星光系",
    },
    EffectDescriptor {
        id: 34,
        name_zh: "潺潺溪流",
        family_zh: "单色系",
    },
];

pub const MATRIX_LIGHTING_EFFECTS: [EffectDescriptor; 11] = [
    EffectDescriptor {
        id: 1,
        name_zh: "按键回响",
        family_zh: "互动",
    },
    EffectDescriptor {
        id: 2,
        name_zh: "WOB 跑马灯",
        family_zh: "文字",
    },
    EffectDescriptor {
        id: 3,
        name_zh: "心跳律动",
        family_zh: "情感",
    },
    EffectDescriptor {
        id: 4,
        name_zh: "心形涟漪",
        family_zh: "情感",
    },
    EffectDescriptor {
        id: 5,
        name_zh: "吃豆人",
        family_zh: "像素",
    },
    EffectDescriptor {
        id: 6,
        name_zh: "拔剑出鞘",
        family_zh: "像素",
    },
    EffectDescriptor {
        id: 7,
        name_zh: "准星脉冲",
        family_zh: "游戏",
    },
    EffectDescriptor {
        id: 8,
        name_zh: "准星旋转",
        family_zh: "游戏",
    },
    EffectDescriptor {
        id: 9,
        name_zh: "坦克大战",
        family_zh: "游戏",
    },
    EffectDescriptor {
        id: 10,
        name_zh: "天气轮换",
        family_zh: "自然",
    },
    EffectDescriptor {
        id: 11,
        name_zh: "细雨绵绵",
        family_zh: "自然",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SocdMode {
    LastInput = 0,
    Key1Priority = 1,
    Key2Priority = 2,
    Neutral = 3,
    FirstInput = 4,
}

impl SocdMode {
    pub const ALL: [SocdMode; 5] = [
        Self::LastInput,
        Self::Key1Priority,
        Self::Key2Priority,
        Self::Neutral,
        Self::FirstInput,
    ];

    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::LastInput,
            1 => Self::Key1Priority,
            2 => Self::Key2Priority,
            3 => Self::Neutral,
            4 => Self::FirstInput,
            _ => Self::LastInput,
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::LastInput => "后按优先（Last Input）",
            Self::Key1Priority => "按键 1 优先",
            Self::Key2Priority => "按键 2 优先",
            Self::Neutral => "双按抵消（Neutral）",
            Self::FirstInput => "先按优先（First Input）",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AdvancedKeyRecord {
    #[default]
    Disabled,
    ModTap {
        layer: u8,
        key1: u8,
        output_keycode: i16,
        hold_10ms: u8, // 1..=255 => 10..=2550 ms
    },
    ToggleHold {
        layer: u8,
        key1: u8,
        output_keycode: i16,
        hold_10ms: u8,
    },
    Socd {
        layer: u8,
        key1: u8,
        key2: u8,
        socd_mode: SocdMode,
    },
    KeyOverride {
        layer: u8,
        key1: u8,
        input_modifiers: u8,
        output_modifiers: u8,
        output_keycode: i16,
    },
}

impl AdvancedKeyRecord {
    pub fn from_bytes(b: &[u8]) -> Self {
        if b.len() < 12 {
            return Self::Disabled;
        }
        match b[0] {
            1 => Self::ModTap {
                layer: b[1],
                key1: b[2],
                output_keycode: i16::from_le_bytes([b[4], b[5]]),
                hold_10ms: b[6].max(1),
            },
            2 => Self::ToggleHold {
                layer: b[1],
                key1: b[2],
                output_keycode: i16::from_le_bytes([b[4], b[5]]),
                hold_10ms: b[6].max(1),
            },
            3 => Self::Socd {
                layer: b[1],
                key1: b[2],
                key2: b[3],
                socd_mode: SocdMode::from_byte(b[4]),
            },
            4 => Self::KeyOverride {
                layer: b[1],
                key1: b[2],
                input_modifiers: b[4],
                output_modifiers: b[5],
                output_keycode: i16::from_le_bytes([b[6], b[7]]),
            },
            _ => Self::Disabled,
        }
    }

    pub fn to_bytes(self) -> [u8; 12] {
        let mut out = [0u8; 12];
        match self {
            Self::Disabled => {}
            Self::ModTap {
                layer,
                key1,
                output_keycode,
                hold_10ms,
            } => {
                out[0] = 1;
                out[1] = layer;
                out[2] = key1;
                out[3] = 0xFF;
                out[4..6].copy_from_slice(&output_keycode.to_le_bytes());
                out[6] = hold_10ms.max(1);
            }
            Self::ToggleHold {
                layer,
                key1,
                output_keycode,
                hold_10ms,
            } => {
                out[0] = 2;
                out[1] = layer;
                out[2] = key1;
                out[3] = 0xFF;
                out[4..6].copy_from_slice(&output_keycode.to_le_bytes());
                out[6] = hold_10ms.max(1);
            }
            Self::Socd {
                layer,
                key1,
                key2,
                socd_mode,
            } => {
                out[0] = 3;
                out[1] = layer;
                out[2] = key1;
                out[3] = key2;
                out[4] = socd_mode as u8;
            }
            Self::KeyOverride {
                layer,
                key1,
                input_modifiers,
                output_modifiers,
                output_keycode,
            } => {
                out[0] = 4;
                out[1] = layer;
                out[2] = key1;
                out[3] = 0xFF;
                out[4] = input_modifiers;
                out[5] = output_modifiers;
                out[6..8].copy_from_slice(&output_keycode.to_le_bytes());
            }
        }
        out
    }

    pub fn mode_label_zh(self) -> &'static str {
        match self {
            Self::Disabled => "未启用",
            Self::ModTap { .. } => "MT 轻按/长按",
            Self::ToggleHold { .. } => "TGL 切换保持",
            Self::Socd { .. } => "SOCD 冲突控制",
            Self::KeyOverride { .. } => "修饰键覆写",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroAction {
    pub keycode: i16,
    pub pressed: bool,
    pub delay_ms: u16,
}

impl MacroAction {
    pub fn from_bytes(b: &[u8]) -> Self {
        if b.len() < 5 {
            return Self {
                keycode: 4,
                pressed: false,
                delay_ms: 0,
            };
        }
        Self {
            keycode: i16::from_le_bytes([b[0], b[1]]),
            pressed: b[2] != 0,
            delay_ms: u16::from_le_bytes([b[3], b[4]]),
        }
    }

    pub fn to_bytes(self) -> [u8; 5] {
        let mut out = [0u8; 5];
        out[0..2].copy_from_slice(&self.keycode.to_le_bytes());
        out[2] = if self.pressed { 1 } else { 0 };
        out[3..5].copy_from_slice(&self.delay_ms.to_le_bytes());
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MacroSlot {
    pub enabled: bool,
    pub actions: Vec<MacroAction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MacroStopType {
    Once = 0,
    LoopUntilRelease = 1,
    LoopUntilPressAgain = 2,
    HoldLoop = 3,
    RepeatCount = 4,
}

impl MacroStopType {
    pub const ALL: [MacroStopType; 5] = [
        Self::Once,
        Self::LoopUntilRelease,
        Self::LoopUntilPressAgain,
        Self::HoldLoop,
        Self::RepeatCount,
    ];

    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::Once,
            1 => Self::LoopUntilRelease,
            2 => Self::LoopUntilPressAgain,
            3 => Self::HoldLoop,
            4 => Self::RepeatCount,
            _ => Self::Once,
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Once => "按下执行一次",
            Self::LoopUntilRelease => "循环，再次松开后结束",
            Self::LoopUntilPressAgain => "循环，再次按下后结束",
            Self::HoldLoop => "按住循环，松开立即停止",
            Self::RepeatCount => "重复指定次数",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroBinding {
    pub key: u8, // 0..=83, or 0xFF if empty
    pub layer: u8,
    pub stop_type: MacroStopType,
    pub macro_index: u8, // 0..=19
    pub repeat_count: u32,
}

impl Default for MacroBinding {
    fn default() -> Self {
        Self {
            key: 0xFF,
            layer: 0,
            stop_type: MacroStopType::Once,
            macro_index: 0,
            repeat_count: 1,
        }
    }
}

impl MacroBinding {
    pub fn is_empty(&self) -> bool {
        self.key == 0xFF
            || self.key as usize >= KEY_COUNT_TOTAL
            || self.layer as usize >= LAYER_COUNT
            || self.macro_index as usize >= MACRO_SLOTS
    }

    pub fn from_bytes(b: &[u8]) -> Self {
        if b.len() < 8 {
            return Self::default();
        }
        Self {
            key: b[0],
            layer: b[1],
            stop_type: MacroStopType::from_byte(b[2]),
            macro_index: b[3],
            repeat_count: u32::from_le_bytes([b[4], b[5], b[6], b[7]]),
        }
    }

    pub fn to_bytes(self) -> [u8; 8] {
        let mut out = [0u8; 8];
        out[0] = self.key;
        out[1] = self.layer;
        out[2] = self.stop_type as u8;
        out[3] = self.macro_index;
        let rep = if self.stop_type == MacroStopType::RepeatCount {
            self.repeat_count.max(1)
        } else {
            0
        };
        out[4..8].copy_from_slice(&rep.to_le_bytes());
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FirmwareInfo {
    pub main_version: [u8; 3],
    pub receiver_version: Option<[u8; 3]>,
    pub ips_version: Option<[u8; 3]>,
}

impl FirmwareInfo {
    pub fn main_version_string(&self) -> String {
        format_fw_version(self.main_version)
    }

    pub fn main_revision(&self) -> u32 {
        ((self.main_version[0] as u32) << 16)
            | ((self.main_version[1] as u32) << 8)
            | (self.main_version[2] as u32)
    }

    pub fn receiver_version_string(&self) -> Option<String> {
        self.receiver_version.map(format_fw_version)
    }

    pub fn ips_version_string(&self) -> Option<String> {
        self.ips_version.map(format_fw_version)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemSettings {
    pub polling_rate: PollingRate,
    pub light_sleep_secs: u16,
    pub deep_sleep_secs: u16,
    pub press_debounce: Vec<u8>,   // 81 bytes
    pub release_debounce: Vec<u8>, // 81 bytes
    pub mac_mode: bool,
    pub win_locked: bool,
    pub low_battery_threshold: u8,
    pub total_key_presses: u64,
    pub total_runtime_secs: u64,
    pub top_right_module: TopRightModule,
}

impl Default for SystemSettings {
    fn default() -> Self {
        Self {
            polling_rate: PollingRate::Hz1000,
            light_sleep_secs: 300,
            deep_sleep_secs: 600,
            press_debounce: vec![5; KEY_COUNT_PHYSICAL],
            release_debounce: vec![5; KEY_COUNT_PHYSICAL],
            mac_mode: false,
            win_locked: false,
            low_battery_threshold: 10,
            total_key_presses: 0,
            total_runtime_secs: 0,
            top_right_module: TopRightModule::None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceSnapshot {
    pub connection: ConnectionKind,
    pub product_name: String,
    pub firmware: FirmwareInfo,
    pub battery: Option<BatteryInfo>,
    pub active_profile: u8,                    // 0..=3
    pub extra_profiles_enabled: [bool; 2],     // profile 2, profile 3
    pub keymap: Vec<Vec<i16>>,                 // 6 layers x 84 keycodes
    pub advanced_keys: Vec<AdvancedKeyRecord>, // 40 slots
    pub macro_bindings: Vec<MacroBinding>,     // 40 slots
    pub macros: Vec<MacroSlot>,                // 20 global slots
    pub key_lighting: LightingConfig,
    pub key_custom_rgb: Vec<[u8; 3]>, // 82 RGB888
    pub key_static_flags: Vec<bool>,  // 82 flags
    pub matrix_lighting: LightingConfig,
    pub matrix_custom_rgb: Vec<[u8; 3]>, // 49 RGB888
    pub matrix_static_flags: Vec<bool>,  // 49 flags
    pub system: SystemSettings,
}

impl DeviceSnapshot {
    pub fn empty(connection: ConnectionKind, product_name: String) -> Self {
        Self {
            connection,
            product_name,
            firmware: FirmwareInfo::default(),
            battery: None,
            active_profile: 0,
            extra_profiles_enabled: [false, false],
            keymap: vec![vec![1000; KEY_COUNT_TOTAL]; LAYER_COUNT],
            advanced_keys: vec![AdvancedKeyRecord::Disabled; ADVANCED_KEY_SLOTS],
            macro_bindings: vec![MacroBinding::default(); MACRO_BINDING_SLOTS],
            macros: vec![MacroSlot::default(); MACRO_SLOTS],
            key_lighting: LightingConfig::default(),
            key_custom_rgb: vec![[255, 255, 255]; LED_COUNT_KEYS],
            key_static_flags: vec![false; LED_COUNT_KEYS],
            matrix_lighting: LightingConfig {
                mode: 1,
                ..LightingConfig::default()
            },
            matrix_custom_rgb: vec![[255, 255, 255]; MATRIX_LED_COUNT],
            matrix_static_flags: vec![false; MATRIX_LED_COUNT],
            system: SystemSettings::default(),
        }
    }

    pub fn total_macro_actions(&self) -> usize {
        self.macros.iter().map(|m| m.actions.len()).sum()
    }
}
