use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

use iced::keyboard::{key, Key, Location};
use iced::widget::canvas;
use iced::window;
use rainy75_core::{
    get_autostart_state, AudioPalette, DeviceSnapshot, HidDeviceInfo, KeycodeCategory,
    LightingConfig, MacroAction, MacroSlot, MacroStopType, PollingRate, RealtimeFxConfig,
    RealtimeFxMode, SocdMode, KEY_COUNT_PHYSICAL,
};
use serde::{Deserialize, Serialize};

use crate::theme::rgb_to_hsv;
use crate::tray::{TrayAction, TrayController};
use crate::worker::{DeviceWorkerHandle, WorkerEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Keymap,
    AdvancedKeys,
    Lighting,
    Macros,
    KeyTester,
    Profiles,
    Settings,
}

impl NavTab {
    pub const ALL: [NavTab; 7] = [
        Self::Keymap,
        Self::AdvancedKeys,
        Self::Lighting,
        Self::Macros,
        Self::KeyTester,
        Self::Profiles,
        Self::Settings,
    ];

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Keymap => "按键映射",
            Self::AdvancedKeys => "高级按键",
            Self::Lighting => "灯光控制",
            Self::Macros => "宏编辑器",
            Self::KeyTester => "按键测试",
            Self::Profiles => "配置方案",
            Self::Settings => "系统设置",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingSubTab {
    Effects,
    PerKey,
    RealtimeFx,
    Matrix,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvModeChoice {
    ModTap,
    ToggleHold,
    Socd,
    KeyOverride,
}

impl AdvModeChoice {
    pub const ALL: [AdvModeChoice; 4] = [
        Self::ModTap,
        Self::ToggleHold,
        Self::Socd,
        Self::KeyOverride,
    ];

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::ModTap => "MT 轻按/长按",
            Self::ToggleHold => "TGL 切换保持",
            Self::Socd => "SOCD 冲突控制",
            Self::KeyOverride => "修饰键覆写",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvPickTarget {
    Key1,
    Key2,
}

#[derive(Debug, Clone)]
pub struct ToastMessage {
    pub text: String,
    pub is_error: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPreferences {
    pub dark_mode: bool,
    pub close_to_tray: bool,
    #[serde(skip)]
    pub autostart: bool,
    pub start_minimized: bool,
}

impl Default for AppPreferences {
    fn default() -> Self {
        let (autostart, reg_minimized) = get_autostart_state();
        Self {
            dark_mode: true,
            close_to_tray: true,
            autostart,
            start_minimized: reg_minimized,
        }
    }
}

impl AppPreferences {
    fn prefs_path() -> Option<PathBuf> {
        std::env::var_os("APPDATA")
            .map(|dir| PathBuf::from(dir).join("Rainy75-RS").join("prefs.json"))
    }

    pub fn load() -> Self {
        let (autostart, reg_minimized) = get_autostart_state();
        let mut prefs = Self::prefs_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .unwrap_or_default();
        prefs.autostart = autostart;
        if autostart {
            prefs.start_minimized = reg_minimized;
        }
        prefs
    }

    pub fn save(&self) {
        if let Some(path) = Self::prefs_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(path, json);
            }
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum Message {
    Worker(WorkerEvent),
    Tray(TrayAction),
    WindowOpened(window::Id),
    WindowCloseRequested(window::Id),
    ShowMainWindow(Option<window::Id>),
    HideMainWindow(Option<window::Id>),
    WindowUnfocused,
    QuitApp,

    // Global keyboard events (active only on KeyTester tab or while macro recording)
    KeyEventPressed {
        physical: key::Physical,
        key: Key,
        location: Location,
    },
    KeyEventReleased {
        key: Key,
        location: Location,
    },

    // Navigation & Connection
    SelectTab(NavTab),
    Reconnect,
    SelectDevice(String),
    RefreshDevice,
    DismissToast,

    // Keymap tab
    SelectLayer(u8),
    SelectKey(usize),
    SelectKeycodeCategory(KeycodeCategory),
    KeycodeSearchChanged(String),
    AssignKeycode(i16),
    RestoreSelectedKeyDefault,
    RestoreCurrentLayerDefaults,

    // Advanced keys tab
    SelectAdvSlot(usize),
    SelectAdvMode(AdvModeChoice),
    AdvLayerChanged(u8),
    AdvKey1Changed(u8),
    AdvKey2Changed(u8),
    AdvSelectPickTarget(AdvPickTarget),
    AdvCanvasKeyClicked(usize),
    AdvOutputChanged(i16),
    AdvHoldMsChanged(u8),
    AdvSocdModeChanged(SocdMode),
    AdvToggleInputMod(u8),
    AdvToggleOutputMod(u8),
    SaveAdvSlot,
    ClearAdvSlot(usize),

    // Lighting tab
    SelectLightingSubTab(LightingSubTab),
    LightingTogglePower(bool),
    LightingSelectEffect(u8),
    LightingHueChanged(u8),
    LightingSatChanged(u8),
    LightingBriChanged(u8),
    LightingPickHsv {
        h: u8,
        s: u8,
        v: u8,
    },
    LightingSpeedChanged(u8),
    LightingDirectionChanged(u8),
    LightingColorModeChanged(u8),
    ApplyKeyLighting,
    ToggleLivePreview(bool),
    PerKeyToggleSelect(usize),
    PerKeyQuickSelect(&'static str),
    PerKeyColorR(u8),
    PerKeyColorG(u8),
    PerKeyColorB(u8),
    PerKeyPickSwatch([u8; 3]),
    PerKeyPickHsv {
        h: u8,
        s: u8,
        v: u8,
    },
    ApplyPerKeyStatic,
    ClearSelectedPerKeyStatic,
    ClearAllPerKeyStatic,
    // Realtime USB FX
    FxModeChanged(RealtimeFxMode),
    FxPaletteChanged(AudioPalette),
    FxSensitivityChanged(f32),
    FxSmoothingChanged(f32),
    FxBrightnessChanged(u8),
    // Optional 7x7 Matrix
    MatrixTogglePower(bool),
    MatrixSelectEffect(u8),
    MatrixBriChanged(u8),
    MatrixSpeedChanged(u8),
    ApplyMatrixLighting,
    MatrixPaintPixel(usize),
    ClearAllMatrixStatic,

    // Macros tab
    SelectMacroSlot(usize),
    MacroToggleEnabled(bool),
    MacroNewActionKey(i16),
    MacroNewActionDelay(String),
    MacroAddTapAction,
    MacroAddSingleAction(bool),
    MacroUpdateActionDelay(usize, String),
    MacroToggleRecord,
    MacroToggleRecordRealDelay(bool),
    MacroDeleteAction(usize),
    MacroMoveActionUp(usize),
    MacroMoveActionDown(usize),
    MacroClearActions,
    SaveAllMacros,
    // Macro bindings
    MacroToggleBindCanvas(bool),
    MacroBindCanvasKeyClicked(usize),
    BindKeyChanged(u8),
    BindLayerChanged(u8),
    BindStopTypeChanged(MacroStopType),
    BindRepeatChanged(String),
    CreateMacroBinding,
    ClearMacroBinding(usize),

    // Key Matrix Tester tab
    TesterReset,

    // Profiles tab
    SwitchProfile(u8),
    ToggleExtraProfile2(bool),
    ToggleExtraProfile3(bool),
    ExportProfileJson,
    ExportProfileFinished(Result<Option<String>, String>),
    ImportProfileJson,
    ImportProfilePicked(Result<Option<String>, String>),

    // Settings tab
    SetPollingRate(PollingRate),
    SelectLightSleepMins(u16),
    SelectDeepSleepMins(u16),
    PressDebounceChanged(u8),
    ReleaseDebounceChanged(u8),
    ApplyDebounce,
    DebounceToggleCanvas(bool),
    DebounceSelectKey(usize),
    DebounceKeyPressChanged(u8),
    DebounceKeyReleaseChanged(u8),
    ApplyDebounceKey,
    ToggleWinLock(bool),
    ToggleMacMode(bool),
    RequestFactoryReset,
    CancelFactoryReset,
    ConfirmFactoryReset,

    // App preferences
    ToggleDarkMode(bool),
    ToggleIconLicenses,
    ToggleCloseToTray(bool),
    ToggleAutostart(bool),
    ToggleStartMinimized(bool),
}

pub struct RainyApp {
    pub worker: DeviceWorkerHandle,
    pub tray: Option<TrayController>,
    pub main_window_id: Option<window::Id>,
    pub window_hidden: bool,
    pub prefs: AppPreferences,
    pub show_icon_licenses: bool,
    pub keyboard_cache: canvas::Cache,

    pub active_tab: NavTab,
    pub available_devices: Vec<HidDeviceInfo>,
    pub active_device_path: Option<String>,
    pub snapshot: Option<DeviceSnapshot>,
    pub status_text: String,
    pub toast: Option<ToastMessage>,

    // Keymap editor state
    pub active_layer: u8,
    pub selected_key: usize,
    pub keycode_category: KeycodeCategory,
    pub keycode_search: String,

    // Advanced key editor state
    pub adv_slot: usize,
    pub adv_mode: AdvModeChoice,
    pub adv_layer: u8,
    pub adv_key1: u8,
    pub adv_key2: u8,
    pub adv_pick_target: AdvPickTarget,
    pub adv_output: i16,
    pub adv_hold_10ms: u8,
    pub adv_socd: SocdMode,
    pub adv_in_mods: u8,
    pub adv_out_mods: u8,

    // Lighting editor state
    pub lighting_tab: LightingSubTab,
    pub draft_lighting: LightingConfig,
    pub lighting_dirty: bool,
    pub draft_matrix_lighting: LightingConfig,
    pub live_preview: bool,
    pub fx_config: RealtimeFxConfig,
    pub realtime_leds: Option<Vec<[u8; 3]>>,
    pub per_key_selection: BTreeSet<usize>,
    pub paint_rgb: [u8; 3],
    pub paint_hsv: (u8, u8, u8),

    // Macro editor state
    pub draft_macros: Vec<MacroSlot>,
    pub macros_dirty: bool,
    pub selected_macro: usize,
    pub macro_new_key: i16,
    pub macro_new_delay: String,
    pub macro_recording: bool,
    pub macro_record_real_delay: bool,
    pub macro_last_event_at: Option<Instant>,
    pub macro_recording_held: BTreeSet<i16>,
    pub macro_show_bind_canvas: bool,
    pub bind_key: u8,
    pub bind_layer: u8,
    pub bind_stop_type: MacroStopType,
    pub bind_repeat: String,

    // Key Matrix Tester state (100% local, zero HID writes)
    pub tester_held: BTreeSet<usize>,
    pub tester_tested: BTreeSet<usize>,
    pub tester_counts: [u32; KEY_COUNT_PHYSICAL],
    pub tester_total_presses: u64,
    pub tester_nkro_peak: usize,
    pub tester_recent: Vec<String>,

    // System settings draft state
    pub draft_press_debounce: u8,
    pub draft_release_debounce: u8,
    pub debounce_key: usize,
    pub draft_key_press_debounce: u8,
    pub draft_key_release_debounce: u8,
    pub show_debounce_canvas: bool,
    pub confirm_factory_reset: bool,
}

impl RainyApp {
    pub fn load_adv_slot_into_form(&mut self, slot: usize) {
        self.adv_slot = slot.clamp(1, 39);
        self.adv_mode = AdvModeChoice::ModTap;
        self.adv_layer = self.active_layer;
        self.adv_key1 = (self.selected_key.min(80)) as u8;
        self.adv_key2 = 48; // D
        self.adv_pick_target = AdvPickTarget::Key1;
        self.adv_output = -8; // LCtrl
        self.adv_hold_10ms = 30;
        self.adv_socd = SocdMode::LastInput;
        self.adv_in_mods = 0;
        self.adv_out_mods = 0;

        if let Some(snap) = &self.snapshot {
            if let Some(&rec) = snap.advanced_keys.get(self.adv_slot) {
                match rec {
                    rainy75_core::AdvancedKeyRecord::Disabled => {}
                    rainy75_core::AdvancedKeyRecord::ModTap {
                        layer,
                        key1,
                        output_keycode,
                        hold_10ms,
                    } => {
                        self.adv_mode = AdvModeChoice::ModTap;
                        self.adv_layer = layer;
                        self.adv_key1 = key1;
                        self.adv_output = output_keycode;
                        self.adv_hold_10ms = hold_10ms;
                    }
                    rainy75_core::AdvancedKeyRecord::ToggleHold {
                        layer,
                        key1,
                        output_keycode,
                        hold_10ms,
                    } => {
                        self.adv_mode = AdvModeChoice::ToggleHold;
                        self.adv_layer = layer;
                        self.adv_key1 = key1;
                        self.adv_output = output_keycode;
                        self.adv_hold_10ms = hold_10ms;
                    }
                    rainy75_core::AdvancedKeyRecord::Socd {
                        layer,
                        key1,
                        key2,
                        socd_mode,
                    } => {
                        self.adv_mode = AdvModeChoice::Socd;
                        self.adv_layer = layer;
                        self.adv_key1 = key1;
                        self.adv_key2 = key2;
                        self.adv_socd = socd_mode;
                    }
                    rainy75_core::AdvancedKeyRecord::KeyOverride {
                        layer,
                        key1,
                        input_modifiers,
                        output_modifiers,
                        output_keycode,
                    } => {
                        self.adv_mode = AdvModeChoice::KeyOverride;
                        self.adv_layer = layer;
                        self.adv_key1 = key1;
                        self.adv_in_mods = input_modifiers;
                        self.adv_out_mods = output_modifiers;
                        self.adv_output = output_keycode;
                    }
                }
            }
        }
        self.keyboard_cache.clear();
    }

    pub fn set_paint_rgb(&mut self, [r, g, b]: [u8; 3]) {
        let (h, s, v) = rgb_to_hsv(r, g, b);
        let (previous_hue, previous_saturation, _) = self.paint_hsv;
        // RGB has no hue at zero saturation and no saturation at zero value.
        self.paint_hsv = (
            if s == 0 { previous_hue } else { h },
            if v == 0 { previous_saturation } else { s },
            v,
        );
        self.paint_rgb = [r, g, b];
    }

    pub fn sync_selected_key_debounce(&mut self) {
        if let Some(snap) = &self.snapshot {
            let idx = self.debounce_key.min(KEY_COUNT_PHYSICAL - 1);
            self.draft_key_press_debounce =
                snap.system.press_debounce.get(idx).copied().unwrap_or(5);
            self.draft_key_release_debounce =
                snap.system.release_debounce.get(idx).copied().unwrap_or(5);
        }
    }

    pub fn push_macro_action(&mut self, action: MacroAction) {
        if let Some(slot) = self.draft_macros.get_mut(self.selected_macro) {
            slot.actions.push(action);
            if !slot.enabled {
                slot.enabled = true;
            }
            self.macros_dirty = true;
        }
    }

    pub fn stop_macro_recording(&mut self) {
        if !self.macro_recording {
            return;
        }
        // Balance any still-held keys with synthetic key-up events so the macro never leaves stuck keys.
        let held: Vec<i16> = self.macro_recording_held.iter().copied().collect();
        self.macro_recording_held.clear();
        for code in held {
            self.push_macro_action(MacroAction {
                keycode: code,
                pressed: false,
                delay_ms: 15,
            });
        }
        self.macro_recording = false;
        self.macro_last_event_at = None;
    }
}
