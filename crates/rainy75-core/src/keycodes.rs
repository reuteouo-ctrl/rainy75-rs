use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeycodeCategory {
    Basic,
    Modifiers,
    Function,
    Navigation,
    Numpad,
    Media,
    Mouse,
    Device,
    Layer,
    Macro,
}

impl KeycodeCategory {
    pub const ALL: [KeycodeCategory; 10] = [
        Self::Basic,
        Self::Modifiers,
        Self::Function,
        Self::Navigation,
        Self::Numpad,
        Self::Media,
        Self::Mouse,
        Self::Device,
        Self::Layer,
        Self::Macro,
    ];

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Basic => "基础字符",
            Self::Modifiers => "修饰键",
            Self::Function => "功能键",
            Self::Navigation => "方向与编辑",
            Self::Numpad => "小键盘",
            Self::Media => "媒体与系统",
            Self::Mouse => "鼠标按键",
            Self::Device => "设备与灯效",
            Self::Layer => "层切换 / 空键",
            Self::Macro => "宏控制",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KeycodeInfo {
    pub code: i16,
    pub short_label: &'static str,
    pub name_zh: &'static str,
    pub category: KeycodeCategory,
    pub assignable: bool,
}

pub const KEYCODE_EMPTY: i16 = 1000;
pub const KEYCODE_MACRO_BASE: i16 = 151;
pub const KEYCODE_MACRO_MAX: i16 = 170;
pub const KEYCODE_MACRO_ABORT: i16 = 171;

/// Modifier bitmask names corresponding to bits 0..=7 (codes -8..=-1).
pub const MODIFIER_BITS: [(u8, i16, &'static str); 8] = [
    (0x01, -8, "L-Ctrl"),
    (0x02, -7, "L-Shift"),
    (0x04, -6, "L-Alt"),
    (0x08, -5, "L-Win"),
    (0x10, -4, "R-Ctrl"),
    (0x20, -3, "R-Shift"),
    (0x40, -2, "R-Alt"),
    (0x80, -1, "R-Win"),
];

pub const KEYCODE_CATALOG: &[KeycodeInfo] = &[
    // Modifiers (-8..-1)
    KeycodeInfo { code: -8, short_label: "LCtrl", name_zh: "左 Ctrl", category: KeycodeCategory::Modifiers, assignable: true },
    KeycodeInfo { code: -7, short_label: "LShift", name_zh: "左 Shift", category: KeycodeCategory::Modifiers, assignable: true },
    KeycodeInfo { code: -6, short_label: "LAlt", name_zh: "左 Alt", category: KeycodeCategory::Modifiers, assignable: true },
    KeycodeInfo { code: -5, short_label: "LWin", name_zh: "左 Win / Cmd", category: KeycodeCategory::Modifiers, assignable: true },
    KeycodeInfo { code: -4, short_label: "RCtrl", name_zh: "右 Ctrl", category: KeycodeCategory::Modifiers, assignable: true },
    KeycodeInfo { code: -3, short_label: "RShift", name_zh: "右 Shift", category: KeycodeCategory::Modifiers, assignable: true },
    KeycodeInfo { code: -2, short_label: "RAlt", name_zh: "右 Alt", category: KeycodeCategory::Modifiers, assignable: true },
    KeycodeInfo { code: -1, short_label: "RWin", name_zh: "右 Win / Cmd", category: KeycodeCategory::Modifiers, assignable: true },

    // Letters (4..29)
    KeycodeInfo { code: 4, short_label: "A", name_zh: "A", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 5, short_label: "B", name_zh: "B", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 6, short_label: "C", name_zh: "C", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 7, short_label: "D", name_zh: "D", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 8, short_label: "E", name_zh: "E", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 9, short_label: "F", name_zh: "F", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 10, short_label: "G", name_zh: "G", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 11, short_label: "H", name_zh: "H", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 12, short_label: "I", name_zh: "I", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 13, short_label: "J", name_zh: "J", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 14, short_label: "K", name_zh: "K", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 15, short_label: "L", name_zh: "L", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 16, short_label: "M", name_zh: "M", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 17, short_label: "N", name_zh: "N", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 18, short_label: "O", name_zh: "O", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 19, short_label: "P", name_zh: "P", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 20, short_label: "Q", name_zh: "Q", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 21, short_label: "R", name_zh: "R", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 22, short_label: "S", name_zh: "S", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 23, short_label: "T", name_zh: "T", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 24, short_label: "U", name_zh: "U", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 25, short_label: "V", name_zh: "V", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 26, short_label: "W", name_zh: "W", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 27, short_label: "X", name_zh: "X", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 28, short_label: "Y", name_zh: "Y", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 29, short_label: "Z", name_zh: "Z", category: KeycodeCategory::Basic, assignable: true },

    // Digits (30..39)
    KeycodeInfo { code: 30, short_label: "1", name_zh: "1 !", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 31, short_label: "2", name_zh: "2 @", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 32, short_label: "3", name_zh: "3 #", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 33, short_label: "4", name_zh: "4 $", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 34, short_label: "5", name_zh: "5 %", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 35, short_label: "6", name_zh: "6 ^", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 36, short_label: "7", name_zh: "7 &", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 37, short_label: "8", name_zh: "8 *", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 38, short_label: "9", name_zh: "9 (", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 39, short_label: "0", name_zh: "0 )", category: KeycodeCategory::Basic, assignable: true },

    // Basic punctuation & controls (40..57)
    KeycodeInfo { code: 40, short_label: "Enter", name_zh: "回车 Enter", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 41, short_label: "Esc", name_zh: "Esc", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 42, short_label: "Bksp", name_zh: "退格 Backspace", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 43, short_label: "Tab", name_zh: "Tab", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 44, short_label: "Space", name_zh: "空格 Space", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 45, short_label: "-", name_zh: "- _", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 46, short_label: "=", name_zh: "= +", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 47, short_label: "[", name_zh: "[ {", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 48, short_label: "]", name_zh: "] }", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 49, short_label: "\\", name_zh: "\\ |", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 51, short_label: ";", name_zh: "; :", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 52, short_label: "'", name_zh: "' \"", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 53, short_label: "`", name_zh: "` ~", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 54, short_label: ",", name_zh: ", <", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 55, short_label: ".", name_zh: ". >", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 56, short_label: "/", name_zh: "/ ?", category: KeycodeCategory::Basic, assignable: true },
    KeycodeInfo { code: 57, short_label: "Caps", name_zh: "大写锁定 CapsLock", category: KeycodeCategory::Basic, assignable: true },

    // Function keys (58..69, 104..115)
    KeycodeInfo { code: 58, short_label: "F1", name_zh: "F1", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 59, short_label: "F2", name_zh: "F2", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 60, short_label: "F3", name_zh: "F3", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 61, short_label: "F4", name_zh: "F4", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 62, short_label: "F5", name_zh: "F5", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 63, short_label: "F6", name_zh: "F6", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 64, short_label: "F7", name_zh: "F7", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 65, short_label: "F8", name_zh: "F8", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 66, short_label: "F9", name_zh: "F9", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 67, short_label: "F10", name_zh: "F10", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 68, short_label: "F11", name_zh: "F11", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 69, short_label: "F12", name_zh: "F12", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 104, short_label: "F13", name_zh: "F13", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 105, short_label: "F14", name_zh: "F14", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 106, short_label: "F15", name_zh: "F15", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 107, short_label: "F16", name_zh: "F16", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 108, short_label: "F17", name_zh: "F17", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 109, short_label: "F18", name_zh: "F18", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 110, short_label: "F19", name_zh: "F19", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 111, short_label: "F20", name_zh: "F20", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 112, short_label: "F21", name_zh: "F21", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 113, short_label: "F22", name_zh: "F22", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 114, short_label: "F23", name_zh: "F23", category: KeycodeCategory::Function, assignable: true },
    KeycodeInfo { code: 115, short_label: "F24", name_zh: "F24", category: KeycodeCategory::Function, assignable: true },

    // Navigation & editing (70..82, 101, 118)
    KeycodeInfo { code: 70, short_label: "PrtSc", name_zh: "截屏 PrintScreen", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 71, short_label: "ScrLk", name_zh: "滚动锁定 ScrollLock", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 72, short_label: "Pause", name_zh: "暂停 Pause", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 73, short_label: "Ins", name_zh: "插入 Insert", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 74, short_label: "Home", name_zh: "Home", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 75, short_label: "PgUp", name_zh: "上翻页 PageUp", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 76, short_label: "Del", name_zh: "删除 Delete", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 77, short_label: "End", name_zh: "End", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 78, short_label: "PgDn", name_zh: "下翻页 PageDown", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 82, short_label: "Up", name_zh: "方向上 ↑", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 80, short_label: "Left", name_zh: "方向左 ←", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 81, short_label: "Down", name_zh: "方向下 ↓", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 79, short_label: "Right", name_zh: "方向右 →", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 101, short_label: "App", name_zh: "右键菜单 Application", category: KeycodeCategory::Navigation, assignable: true },
    KeycodeInfo { code: 118, short_label: "Menu", name_zh: "菜单 Menu", category: KeycodeCategory::Navigation, assignable: true },

    // Numpad (83..99)
    KeycodeInfo { code: 83, short_label: "NumLk", name_zh: "小键盘锁 NumLock", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 84, short_label: "Num/", name_zh: "小键盘 /", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 85, short_label: "Num*", name_zh: "小键盘 *", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 86, short_label: "Num-", name_zh: "小键盘 -", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 87, short_label: "Num+", name_zh: "小键盘 +", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 88, short_label: "NumEnt", name_zh: "小键盘回车", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 89, short_label: "Num1", name_zh: "小键盘 1", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 90, short_label: "Num2", name_zh: "小键盘 2", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 91, short_label: "Num3", name_zh: "小键盘 3", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 92, short_label: "Num4", name_zh: "小键盘 4", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 93, short_label: "Num5", name_zh: "小键盘 5", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 94, short_label: "Num6", name_zh: "小键盘 6", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 95, short_label: "Num7", name_zh: "小键盘 7", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 96, short_label: "Num8", name_zh: "小键盘 8", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 97, short_label: "Num9", name_zh: "小键盘 9", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 98, short_label: "Num0", name_zh: "小键盘 0", category: KeycodeCategory::Numpad, assignable: true },
    KeycodeInfo { code: 99, short_label: "Num.", name_zh: "小键盘 .", category: KeycodeCategory::Numpad, assignable: true },

    // Media & OS shortcuts (201..224)
    KeycodeInfo { code: 201, short_label: "Vol+", name_zh: "音量 +", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 202, short_label: "Vol-", name_zh: "音量 -", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 203, short_label: "Mute", name_zh: "静音", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 204, short_label: "Play", name_zh: "播放 / 暂停", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 205, short_label: "Stop", name_zh: "停止播放", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 206, short_label: "Prev", name_zh: "上一曲", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 207, short_label: "Next", name_zh: "下一曲", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 208, short_label: "Calc", name_zh: "计算器", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 209, short_label: "Mail", name_zh: "邮件", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 210, short_label: "Files", name_zh: "文件资源管理器", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 211, short_label: "Search", name_zh: "浏览器搜索", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 212, short_label: "BHome", name_zh: "浏览器主页", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 213, short_label: "BBack", name_zh: "浏览器后退", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 214, short_label: "BStop", name_zh: "浏览器停止", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 215, short_label: "BFwd", name_zh: "浏览器前进", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 216, short_label: "BRef", name_zh: "浏览器刷新", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 217, short_label: "BFav", name_zh: "浏览器书签", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 218, short_label: "CtrlP", name_zh: "控制面板", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 219, short_label: "Media", name_zh: "媒体播放器", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 220, short_label: "Scr+", name_zh: "屏幕亮度 +", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 221, short_label: "Scr-", name_zh: "屏幕亮度 -", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 222, short_label: "Launch", name_zh: "Mac 启动台", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 223, short_label: "MissC", name_zh: "Mac 调度中心", category: KeycodeCategory::Media, assignable: true },
    KeycodeInfo { code: 224, short_label: "Siri", name_zh: "Mac 助手", category: KeycodeCategory::Media, assignable: true },

    // Mouse (251..255)
    KeycodeInfo { code: 251, short_label: "M-L", name_zh: "鼠标左键", category: KeycodeCategory::Mouse, assignable: true },
    KeycodeInfo { code: 252, short_label: "M-R", name_zh: "鼠标右键", category: KeycodeCategory::Mouse, assignable: true },
    KeycodeInfo { code: 253, short_label: "M-Mid", name_zh: "鼠标中键", category: KeycodeCategory::Mouse, assignable: true },
    KeycodeInfo { code: 254, short_label: "M-4", name_zh: "鼠标侧键 4（后退）", category: KeycodeCategory::Mouse, assignable: true },
    KeycodeInfo { code: 255, short_label: "M-5", name_zh: "鼠标侧键 5（前进）", category: KeycodeCategory::Mouse, assignable: true },

    // Device / Lighting / Wireless (306..370)
    KeycodeInfo { code: 306, short_label: "Esc/~", name_zh: "Esc / ~", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 307, short_label: "Prof1", name_zh: "切换配置 1", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 308, short_label: "Prof2", name_zh: "切换配置 2", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 309, short_label: "Prof3", name_zh: "切换配置 3", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 310, short_label: "Prof4", name_zh: "切换配置 4", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 311, short_label: "Bri+", name_zh: "键灯亮度 +", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 312, short_label: "Bri-", name_zh: "键灯亮度 -", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 313, short_label: "FX+", name_zh: "下一灯效", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 314, short_label: "FX-", name_zh: "上一灯效", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 315, short_label: "LED", name_zh: "键灯开关", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 316, short_label: "WinLk", name_zh: "锁 Win 开关", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 317, short_label: "Spd+", name_zh: "灯效速度 +", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 318, short_label: "Spd-", name_zh: "灯效速度 -", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 319, short_label: "Reset", name_zh: "恢复出厂设置（固件保留）", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 322, short_label: "Color", name_zh: "键灯颜色切换", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 323, short_label: "Mtx-", name_zh: "上一灯板灯效", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 324, short_label: "Mtx+", name_zh: "下一灯板灯效", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 325, short_label: "Mtx", name_zh: "灯板开关", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 334, short_label: "MtxC", name_zh: "灯板颜色切换", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 335, short_label: "MSpd+", name_zh: "灯板速度 +", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 336, short_label: "MSpd-", name_zh: "灯板速度 -", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 337, short_label: "MBri+", name_zh: "灯板亮度 +", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 338, short_label: "MBri-", name_zh: "灯板亮度 -", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 339, short_label: "KnobM", name_zh: "旋钮功能切换", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 345, short_label: "LCD", name_zh: "键盘屏幕开关", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 346, short_label: "LBri+", name_zh: "键盘屏幕亮度 +", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 347, short_label: "LBri-", name_zh: "键盘屏幕亮度 -", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 348, short_label: "LMod-", name_zh: "上一屏幕模式", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 349, short_label: "LMod+", name_zh: "下一屏幕模式", category: KeycodeCategory::Device, assignable: false },
    KeycodeInfo { code: 351, short_label: "Win", name_zh: "Win 模式", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 352, short_label: "Mac", name_zh: "Mac 模式", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 353, short_label: "Batt", name_zh: "显示电量", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 354, short_label: "BT1", name_zh: "蓝牙 1", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 355, short_label: "BT2", name_zh: "蓝牙 2", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 356, short_label: "BT3", name_zh: "蓝牙 3", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 357, short_label: "2.4G", name_zh: "2.4G 模式", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 358, short_label: "USB", name_zh: "USB 模式", category: KeycodeCategory::Device, assignable: true },
    KeycodeInfo { code: 370, short_label: "Rate", name_zh: "USB 回报率切换", category: KeycodeCategory::Device, assignable: true },

    // Layer / Fn & Empty (401..405, 1000)
    KeycodeInfo { code: 401, short_label: "Fn1", name_zh: "Fn 1（切至层 1）", category: KeycodeCategory::Layer, assignable: true },
    KeycodeInfo { code: 402, short_label: "Fn2", name_zh: "Fn 2（切至层 2）", category: KeycodeCategory::Layer, assignable: true },
    KeycodeInfo { code: 403, short_label: "Fn3", name_zh: "Fn 3（切至层 3）", category: KeycodeCategory::Layer, assignable: true },
    KeycodeInfo { code: 404, short_label: "Fn4", name_zh: "Fn 4（切至层 4）", category: KeycodeCategory::Layer, assignable: true },
    KeycodeInfo { code: 405, short_label: "Fn5", name_zh: "Fn 5（切至层 5）", category: KeycodeCategory::Layer, assignable: true },
    KeycodeInfo { code: 1000, short_label: "空", name_zh: "空键（禁用）", category: KeycodeCategory::Layer, assignable: true },

    // Macro control
    KeycodeInfo { code: 171, short_label: "停宏", name_zh: "中止正在执行的宏", category: KeycodeCategory::Macro, assignable: true },
];

pub fn lookup_keycode(code: i16) -> Option<&'static KeycodeInfo> {
    KEYCODE_CATALOG.iter().find(|k| k.code == code)
}

pub fn keycode_short_label(code: i16) -> String {
    if (KEYCODE_MACRO_BASE..=KEYCODE_MACRO_MAX).contains(&code) {
        return format!("M{}", code - KEYCODE_MACRO_BASE + 1);
    }
    if let Some(info) = lookup_keycode(code) {
        info.short_label.to_string()
    } else {
        format!("#{code}")
    }
}

pub fn keycode_display_name(code: i16) -> String {
    if (KEYCODE_MACRO_BASE..=KEYCODE_MACRO_MAX).contains(&code) {
        return format!("宏 {}", code - KEYCODE_MACRO_BASE + 1);
    }
    if let Some(info) = lookup_keycode(code) {
        info.name_zh.to_string()
    } else {
        format!("未知键码 ({code})")
    }
}

/// Allowed inside macro actions (and basic subset).
pub fn is_basic_output(code: i16) -> bool {
    matches!(
        code,
        -8..=-1 | 4..=49 | 51..=99 | 101 | 104..=115 | 118 | 251..=255
    )
}

/// Allowed as a normal keymap assignment.
pub fn is_valid_keymap_output(code: i16) -> bool {
    is_basic_output(code)
        || matches!(
            code,
            171 | 201..=224 | 306..=318 | 322 | 339 | 351..=358 | 370 | 401..=405 | 1000
        )
}

/// Allowed as an Advanced Key output (`allow_fn = true` for Mode 2 TGL).
pub fn is_valid_advanced_output(code: i16, allow_fn: bool) -> bool {
    is_basic_output(code)
        || matches!(code, 201..=224 | 1000)
        || (allow_fn && (401..=405).contains(&code))
}
