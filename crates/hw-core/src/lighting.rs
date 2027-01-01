use std::collections::HashMap;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::HwResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardLightTier {
    PerKeySpectrum,
    LampArray24,
    FourZoneRgb,
    WhiteBacklight,
    #[default]
    Unavailable,
}

impl KeyboardLightTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::PerKeySpectrum => "Per-Key Spectrum HID",
            Self::LampArray24 => "24-Zone LampArray HID",
            Self::FourZoneRgb => "4-Zone HID RGB",
            Self::WhiteBacklight => "Single-Lit White",
            Self::Unavailable => "None",
        }
    }

    pub fn color_depth_label(self) -> &'static str {
        match self {
            Self::PerKeySpectrum | Self::LampArray24 | Self::FourZoneRgb => "16.7M RGB",
            Self::WhiteBacklight => "White (Off / Low / High)",
            Self::Unavailable => "None",
        }
    }

    pub fn max_rate_label(self) -> &'static str {
        match self {
            Self::PerKeySpectrum => "60 Hz · 960B HID",
            Self::LampArray24 => "60 Hz · LampArray",
            Self::FourZoneRgb => "60 Hz · 33B HID",
            Self::WhiteBacklight => "Safe EC · ~10 Hz",
            Self::Unavailable => "N/A",
        }
    }

    pub fn is_rgb(self) -> bool {
        matches!(
            self,
            Self::PerKeySpectrum | Self::FourZoneRgb | Self::LampArray24
        )
    }

    pub fn zone_count(self) -> u8 {
        match self {
            Self::PerKeySpectrum => 101,
            Self::LampArray24 => 24,
            Self::FourZoneRgb => 4,
            Self::WhiteBacklight => 1,
            Self::Unavailable => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WhiteBacklightLevel {
    #[default]
    Off = 0,
    Low = 1,
    High = 2,
    Auto = 3,
}

impl WhiteBacklightLevel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Low => "Low",
            Self::High => "High",
            Self::Auto => "Auto",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RgbColor {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const BLACK: Self = Self::new(0, 0, 0);
    pub const ICE_WHITE: Self = Self::new(0xE2, 0xF1, 0xFF);

    pub fn scaled(self, brightness_pct: u8) -> Self {
        let factor = (brightness_pct.min(100) as f32) / 100.0;
        Self {
            r: (self.r as f32 * factor).round().clamp(0.0, 255.0) as u8,
            g: (self.g as f32 * factor).round().clamp(0.0, 255.0) as u8,
            b: (self.b as f32 * factor).round().clamp(0.0, 255.0) as u8,
        }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let trimmed = hex.trim().trim_start_matches('#');
        if trimmed.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&trimmed[0..2], 16).ok()?;
        let g = u8::from_str_radix(&trimmed[2..4], 16).ok()?;
        let b = u8::from_str_radix(&trimmed[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }

    /// Converts 24-bit sRGB `[0..=255]` into `(hue: 0..360, sat: 0..1, val: 0..1)`.
    pub fn to_hsv(self) -> (f32, f32, f32) {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        let h = if d <= 1e-5 {
            0.0
        } else if (max - r).abs() <= 1e-5 {
            60.0 * (((g - b) / d).rem_euclid(6.0))
        } else if (max - g).abs() <= 1e-5 {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        let s = if max <= 1e-5 { 0.0 } else { d / max };
        (h.clamp(0.0, 360.0), s.clamp(0.0, 1.0), max.clamp(0.0, 1.0))
    }

    /// Converts `(hue: 0..360, sat: 0..1, val: 0..1)` into exact 24-bit sRGB `[0..=255]`.
    pub fn from_hsv(hue: f32, sat: f32, val: f32) -> Self {
        let h = hue.rem_euclid(360.0);
        let s = sat.clamp(0.0, 1.0);
        let v = val.clamp(0.0, 1.0);
        let c = v * s;
        let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
        let m = v - c;
        let (r1, g1, b1) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        Self {
            r: ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            g: ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            b: ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        }
    }
}

impl Default for RgbColor {
    fn default() -> Self {
        Self::ICE_WHITE
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LightingEffect {
    Off,
    #[default]
    Static,
    Breath,
    Smooth,
    WaveLeft,
    WaveRight,
}

impl LightingEffect {
    pub fn to_four_zone_code(self) -> u8 {
        match self {
            Self::Off => 0x00,
            Self::Static => 0x01,
            Self::Breath => 0x03,
            Self::Smooth => 0x04,
            Self::WaveLeft | Self::WaveRight => 0x06,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Static => "Static",
            Self::Breath => "Breath",
            Self::Smooth => "Smooth",
            Self::WaveLeft => "Wave Left",
            Self::WaveRight => "Wave Right",
        }
    }
}

/// Complete 12-effect lighting suite arranged in 2 even rows of 6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EffectKind {
    #[default]
    Static,
    #[serde(alias = "breathing")]
    Breathe,
    #[serde(alias = "rainbow_wave", alias = "gradient_wave")]
    Wave,
    ScreenSync,
    #[serde(alias = "audio_visualizer")]
    Music,
    #[serde(alias = "type_reactive")]
    Reactive,
    Aurora,
    Comet,
    #[serde(alias = "fire_ember")]
    Fire,
    Starlight,
    Thermal,
    HardwareNative,
}

impl EffectKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Static => "Static",
            Self::Breathe => "Breathe",
            Self::Wave => "Wave",
            Self::ScreenSync => "Screen Sync",
            Self::Music => "Music",
            Self::Reactive => "Reactive",
            Self::Aurora => "Aurora",
            Self::Comet => "Comet",
            Self::Fire => "Fire / Ember",
            Self::Starlight => "Starlight",
            Self::Thermal => "Thermal",
            Self::HardwareNative => "Hardware Native",
        }
    }

    pub const ROW_1: &'static [Self] = &[
        Self::Static,
        Self::Breathe,
        Self::Wave,
        Self::ScreenSync,
        Self::Music,
        Self::Reactive,
    ];

    pub const ROW_2: &'static [Self] = &[
        Self::Aurora,
        Self::Comet,
        Self::Fire,
        Self::Starlight,
        Self::Thermal,
        Self::HardwareNative,
    ];

    pub const ALL: &'static [Self] = &[
        Self::Static,
        Self::Breathe,
        Self::Wave,
        Self::ScreenSync,
        Self::Music,
        Self::Reactive,
        Self::Aurora,
        Self::Comet,
        Self::Fire,
        Self::Starlight,
        Self::Thermal,
        Self::HardwareNative,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WaveDirection {
    Left,
    #[default]
    Right,
    CenterOut,
    Bounce,
}

impl WaveDirection {
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
            Self::CenterOut => "Center-Out",
            Self::Bounce => "Bounce",
        }
    }

    pub const ALL: &'static [Self] = &[Self::Left, Self::Right, Self::CenterOut, Self::Bounce];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ColorTheme {
    #[default]
    Rainbow,
    ObsidianIce,
    CyberNeon,
    CrimsonEmber,
    MidnightViolet,
    EmeraldAurora,
    SunsetGold,
    Ocean,
    PureWhite,
    Custom,
}

impl ColorTheme {
    pub fn label(self) -> &'static str {
        match self {
            Self::Rainbow => "Rainbow",
            Self::ObsidianIce => "Obsidian Ice",
            Self::CyberNeon => "Cyber Neon",
            Self::CrimsonEmber => "Crimson Ember",
            Self::MidnightViolet => "Midnight Violet",
            Self::EmeraldAurora => "Emerald Aurora",
            Self::SunsetGold => "Sunset Gold",
            Self::Ocean => "Ocean",
            Self::PureWhite => "Pure White",
            Self::Custom => "Custom",
        }
    }

    pub const ALL: &'static [Self] = &[
        Self::Rainbow,
        Self::ObsidianIce,
        Self::CyberNeon,
        Self::CrimsonEmber,
        Self::MidnightViolet,
        Self::EmeraldAurora,
        Self::SunsetGold,
        Self::Ocean,
        Self::PureWhite,
        Self::Custom,
    ];

    pub fn stops(self, c1: RgbColor, c2: RgbColor) -> Vec<RgbColor> {
        match self {
            Self::Rainbow => vec![
                RgbColor::new(0xFF, 0x1A, 0x1A),
                RgbColor::new(0xFF, 0xB0, 0x00),
                RgbColor::new(0x2E, 0xE8, 0x4A),
                RgbColor::new(0x00, 0xD5, 0xFF),
                RgbColor::new(0x2A, 0x4B, 0xFF),
                RgbColor::new(0xC6, 0x2A, 0xFF),
            ],
            Self::ObsidianIce => vec![
                RgbColor::new(0xE2, 0xF1, 0xFF),
                RgbColor::new(0x7D, 0xD3, 0xFC),
                RgbColor::new(0x25, 0x63, 0xEB),
            ],
            Self::CyberNeon => vec![
                RgbColor::new(0xFF, 0x2B, 0xD6),
                RgbColor::new(0x00, 0xF0, 0xFF),
                RgbColor::new(0x7C, 0x3A, 0xED),
            ],
            Self::CrimsonEmber => vec![
                RgbColor::new(0xDC, 0x14, 0x3C),
                RgbColor::new(0xFF, 0x45, 0x00),
                RgbColor::new(0xFF, 0xB3, 0x47),
            ],
            Self::MidnightViolet => vec![
                RgbColor::new(0x4C, 0x1D, 0x95),
                RgbColor::new(0x8B, 0x5C, 0xF6),
                RgbColor::new(0xE8, 0x79, 0xF9),
            ],
            Self::EmeraldAurora => vec![
                RgbColor::new(0x10, 0xB9, 0x81),
                RgbColor::new(0x34, 0xD3, 0x99),
                RgbColor::new(0x22, 0xD3, 0xEE),
            ],
            Self::SunsetGold => vec![
                RgbColor::new(0xFF, 0x5E, 0x62),
                RgbColor::new(0xFF, 0x99, 0x66),
                RgbColor::new(0xFF, 0xD1, 0x66),
            ],
            Self::Ocean => vec![
                RgbColor::new(0x00, 0x77, 0xB6),
                RgbColor::new(0x00, 0xB4, 0xD8),
                RgbColor::new(0x90, 0xE0, 0xEF),
            ],
            Self::PureWhite => vec![RgbColor::new(0xFF, 0xFF, 0xFF)],
            Self::Custom => vec![c1, c2],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MusicMode {
    #[default]
    BandEq,
    CenterShockwave,
    BeatColorJump,
    BassFlash,
    AudioWave,
}

impl MusicMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::BandEq => "4-Band EQ",
            Self::CenterShockwave => "Center Shockwave",
            Self::BeatColorJump => "Beat Color Jump",
            Self::BassFlash => "Bass Flash",
            Self::AudioWave => "Audio Wave",
        }
    }

    pub const ALL: &'static [Self] = &[
        Self::BandEq,
        Self::CenterShockwave,
        Self::BeatColorJump,
        Self::BassFlash,
        Self::AudioWave,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CaptureArea {
    #[default]
    FullScreen,
    BottomEdge,
    CinemaCrop,
}

impl CaptureArea {
    pub fn label(self) -> &'static str {
        match self {
            Self::FullScreen => "Full Screen",
            Self::BottomEdge => "Bottom Edge",
            Self::CinemaCrop => "Cinema Crop",
        }
    }

    pub const ALL: &'static [Self] = &[Self::FullScreen, Self::BottomEdge, Self::CinemaCrop];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ReactiveStyle {
    #[default]
    ZoneRipple,
    KeyFlash,
    TypingHeat,
}

impl ReactiveStyle {
    pub fn label(self) -> &'static str {
        match self {
            Self::ZoneRipple => "Zone Ripple",
            Self::KeyFlash => "Key Flash",
            Self::TypingHeat => "Typing Speed Heat",
        }
    }

    pub const ALL: &'static [Self] = &[Self::ZoneRipple, Self::KeyFlash, Self::TypingHeat];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThermalSource {
    Cpu,
    Gpu,
    #[default]
    Max,
}

impl ThermalSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Gpu => "GPU",
            Self::Max => "Max",
        }
    }

    pub const ALL: &'static [Self] = &[Self::Cpu, Self::Gpu, Self::Max];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NativeMode {
    #[default]
    Static,
    Breath,
    Smooth,
    Wave,
}

impl NativeMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Static => "Static",
            Self::Breath => "Breath",
            Self::Smooth => "Smooth",
            Self::Wave => "Wave",
        }
    }

    pub const ALL: &'static [Self] = &[Self::Static, Self::Breath, Self::Smooth, Self::Wave];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum BatteryLightAction {
    #[default]
    Disabled,
    LightsOff,
    Slot1,
    Slot2,
    Slot3,
    Slot4,
    HardwareNative,
}

impl BatteryLightAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::Disabled => "Off",
            Self::LightsOff => "Off Lighting",
            Self::Slot1 => "Slot 1",
            Self::Slot2 => "Slot 2",
            Self::Slot3 => "Slot 3",
            Self::Slot4 => "Slot 4",
            Self::HardwareNative => "Hardware Native",
        }
    }

    pub const ALL: &'static [Self] = &[
        Self::Disabled,
        Self::LightsOff,
        Self::Slot1,
        Self::Slot2,
        Self::Slot3,
        Self::Slot4,
        Self::HardwareNative,
    ];
}

fn default_true() -> bool {
    true
}
fn default_one() -> f32 {
    1.0
}
fn default_vibrance() -> f32 {
    1.5
}
fn default_screen_smooth() -> u16 {
    100
}
fn default_screen_black_threshold() -> f32 {
    0.08
}
fn default_screen_gamma() -> f32 {
    1.8
}
fn default_screen_green_gain() -> f32 {
    0.90
}
fn default_screen_blue_gain() -> f32 {
    0.82
}
fn default_music_smooth() -> u16 {
    140
}
fn default_reactive_fade() -> u16 {
    400
}
fn default_breathe_floor() -> f32 {
    0.08
}
fn default_music_idle_floor() -> f32 {
    0.08
}
fn default_music_bleed() -> f32 {
    0.08
}
fn default_reactive_base_glow() -> f32 {
    0.10
}
fn default_aurora_contrast() -> f32 {
    1.2
}
fn default_comet_direction() -> WaveDirection {
    WaveDirection::Right
}
fn default_comet_tail() -> f32 {
    0.35
}
fn default_comet_bg_dim() -> f32 {
    0.05
}
fn default_star_density() -> f32 {
    0.5
}
fn default_overlay_color() -> RgbColor {
    RgbColor::new(0x7D, 0xD3, 0xFC)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectParams {
    // Shared theme & speed
    #[serde(default)]
    pub theme: ColorTheme,
    #[serde(default)]
    pub single_color: bool,
    #[serde(default = "default_one")]
    pub speed: f32,
    // Legacy compatibility fields (kept for serde compatibility with saved JSON)
    #[serde(default)]
    pub auto_rainbow: bool,
    #[serde(default = "default_true")]
    pub wave_rainbow: bool,
    #[serde(default)]
    pub wave_direction: WaveDirection,
    #[serde(default)]
    pub color_1: RgbColor,
    #[serde(default)]
    pub color_2: RgbColor,
    // Breathe
    #[serde(default = "default_breathe_floor")]
    pub breathe_floor: f32,
    // Wave
    #[serde(default = "default_one")]
    pub wave_spread: f32,
    // Screen Sync (ZERO manual colors, rich LED color correction & true black cutoff)
    #[serde(default = "default_vibrance")]
    pub screen_vibrance: f32,
    #[serde(default = "default_screen_smooth")]
    pub screen_smoothness_ms: u16,
    #[serde(default)]
    pub screen_floor: f32,
    #[serde(default = "default_true")]
    pub screen_ignore_black_bars: bool,
    #[serde(default)]
    pub screen_capture_area: CaptureArea,
    #[serde(default = "default_screen_black_threshold")]
    pub screen_black_threshold: f32,
    #[serde(default = "default_screen_gamma")]
    pub screen_gamma: f32,
    #[serde(default = "default_one")]
    pub screen_red_gain: f32,
    #[serde(default = "default_screen_green_gain")]
    pub screen_green_gain: f32,
    #[serde(default = "default_screen_blue_gain")]
    pub screen_blue_gain: f32,
    #[serde(default)]
    pub screen_temperature: f32,
    // Music
    #[serde(default)]
    pub music_mode: MusicMode,
    #[serde(default = "default_one")]
    pub music_sensitivity: f32,
    #[serde(default = "default_music_smooth")]
    pub music_smoothness_ms: u16,
    #[serde(default)]
    pub music_custom_color: bool,
    #[serde(default = "default_music_idle_floor")]
    pub music_idle_floor: f32,
    #[serde(default = "default_music_bleed")]
    pub music_bleed: f32,
    // Reactive
    #[serde(default)]
    pub reactive_style: ReactiveStyle,
    #[serde(default = "default_true")]
    pub reactive_auto_color: bool,
    #[serde(default = "default_reactive_fade")]
    pub reactive_fade_ms: u16,
    #[serde(default = "default_reactive_base_glow")]
    pub reactive_base_glow: f32,
    // Aurora / Comet / Fire / Starlight / Thermal / Native
    #[serde(default = "default_aurora_contrast")]
    pub aurora_contrast: f32,
    #[serde(default = "default_comet_direction")]
    pub comet_direction: WaveDirection,
    #[serde(default = "default_comet_tail")]
    pub comet_tail: f32,
    #[serde(default = "default_comet_bg_dim")]
    pub comet_bg_dim: f32,
    #[serde(default = "default_one")]
    pub fire_intensity: f32,
    #[serde(default = "default_star_density")]
    pub star_density: f32,
    #[serde(default)]
    pub thermal_source: ThermalSource,
    #[serde(default)]
    pub native_mode: NativeMode,
    // Stackable Typing Ripple Overlay
    #[serde(default)]
    pub overlay_enabled: bool,
    #[serde(default = "default_true")]
    pub overlay_white_flash: bool,
    #[serde(default = "default_overlay_color")]
    pub overlay_color: RgbColor,
}

impl Default for EffectParams {
    fn default() -> Self {
        Self {
            theme: ColorTheme::Rainbow,
            single_color: false,
            speed: 1.0,
            auto_rainbow: true,
            wave_rainbow: true,
            wave_direction: WaveDirection::Right,
            color_1: RgbColor::new(0x3B, 0x82, 0xF6),
            color_2: RgbColor::new(0xEF, 0x44, 0x44),
            breathe_floor: 0.08,
            wave_spread: 1.0,
            screen_vibrance: 1.5,
            screen_smoothness_ms: 100,
            screen_floor: 0.0,
            screen_ignore_black_bars: true,
            screen_capture_area: CaptureArea::FullScreen,
            screen_black_threshold: default_screen_black_threshold(),
            screen_gamma: default_screen_gamma(),
            screen_red_gain: 1.0,
            screen_green_gain: default_screen_green_gain(),
            screen_blue_gain: default_screen_blue_gain(),
            screen_temperature: 0.0,
            music_mode: MusicMode::BandEq,
            music_sensitivity: 1.0,
            music_smoothness_ms: 140,
            music_custom_color: false,
            music_idle_floor: 0.08,
            music_bleed: 0.08,
            reactive_style: ReactiveStyle::ZoneRipple,
            reactive_auto_color: true,
            reactive_fade_ms: 400,
            reactive_base_glow: 0.10,
            aurora_contrast: 1.2,
            comet_direction: WaveDirection::Right,
            comet_tail: 0.35,
            comet_bg_dim: 0.05,
            fire_intensity: 1.0,
            star_density: 0.5,
            thermal_source: ThermalSource::Max,
            native_mode: NativeMode::Static,
            overlay_enabled: false,
            overlay_white_flash: true,
            overlay_color: default_overlay_color(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SystemEventOverlayKind {
    AcPlugIn,
    AcUnplug,
    FnQMode,
    LevelPreview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventOverlaySettings {
    pub crossfade_enabled: bool,
    pub crossfade_ms: u16,
    pub ac_plug_in: bool,
    pub ac_unplug: bool,
    pub fn_q_pulse: bool,
    pub level_preview: bool,
    pub idle_dim_enabled: bool,
    pub idle_timeout_min: u8,
    #[serde(default)]
    pub white_event_blink: bool,
}

impl Default for EventOverlaySettings {
    fn default() -> Self {
        Self {
            crossfade_enabled: true,
            crossfade_ms: 350,
            ac_plug_in: true,
            ac_unplug: true,
            fn_q_pulse: true,
            level_preview: false,
            idle_dim_enabled: false,
            idle_timeout_min: 3,
            white_event_blink: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HidPaceMode {
    #[default]
    AutoPace,
    Hz15,
    Hz20,
    Hz25,
    Hz30,
    Hz45,
    Hz60,
}

impl HidPaceMode {
    pub fn target_hz(self) -> u32 {
        match self {
            Self::AutoPace | Self::Hz60 => 60,
            Self::Hz45 => 45,
            Self::Hz30 => 30,
            Self::Hz25 => 25,
            Self::Hz20 => 20,
            Self::Hz15 => 15,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LedCalibration {
    pub r_gain: f32,
    pub g_gain: f32,
    pub b_gain: f32,
}

impl Default for LedCalibration {
    fn default() -> Self {
        Self {
            r_gain: 1.0,
            g_gain: 1.0,
            b_gain: 1.0,
        }
    }
}

impl LedCalibration {
    pub const LENOVO_WARM_WHITE: Self = Self {
        r_gain: 1.0,
        g_gain: 0.86,
        b_gain: 0.78,
    };

    pub fn is_warm_white(self) -> bool {
        (self.g_gain - 0.86).abs() < 0.02 && (self.b_gain - 0.78).abs() < 0.02
    }

    pub fn clamped(self) -> Self {
        Self {
            r_gain: self.r_gain.clamp(0.5, 1.0),
            g_gain: self.g_gain.clamp(0.5, 1.0),
            b_gain: self.b_gain.clamp(0.5, 1.0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LightingAutomations {
    #[serde(default)]
    pub on_battery: BatteryLightAction,
    #[serde(default)]
    pub sync_fn_q: bool,
    #[serde(default)]
    pub fn_q_quiet: Option<u8>,
    #[serde(default)]
    pub fn_q_balanced: Option<u8>,
    #[serde(default)]
    pub fn_q_performance: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WhiteEffectKind {
    #[default]
    Static,
    MusicPulse,
    Breathe,
    ReactiveFlash,
    ThermalPulse,
}

impl WhiteEffectKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Static => "Static",
            Self::MusicPulse => "Music Pulse",
            Self::Breathe => "Breathe",
            Self::ReactiveFlash => "Reactive",
            Self::ThermalPulse => "Thermal",
        }
    }

    pub const ALL: &'static [Self] = &[
        Self::Static,
        Self::MusicPulse,
        Self::Breathe,
        Self::ReactiveFlash,
        Self::ThermalPulse,
    ];
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhiteEffectSettings {
    #[serde(default)]
    pub effect: WhiteEffectKind,
    #[serde(default)]
    pub base_level: WhiteBacklightLevel,
    #[serde(default = "default_one")]
    pub music_sensitivity: f32,
    #[serde(default = "default_music_threshold")]
    pub beat_threshold: f32,
    #[serde(default = "default_one")]
    pub speed: f32,
    #[serde(default = "default_reactive_fade")]
    pub reactive_hold_ms: u16,
    #[serde(default = "default_white_thermal_warn")]
    pub thermal_warn_c: u8,
}

fn default_music_threshold() -> f32 {
    0.42
}

fn default_white_thermal_warn() -> u8 {
    75
}

impl Default for WhiteEffectSettings {
    fn default() -> Self {
        Self {
            effect: WhiteEffectKind::Static,
            base_level: WhiteBacklightLevel::Low,
            music_sensitivity: 1.15,
            beat_threshold: 0.42,
            speed: 1.0,
            reactive_hold_ms: 450,
            thermal_warn_c: 75,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineSettings {
    pub pace_mode: HidPaceMode,
    pub perceptual_gamma: f32,
    pub ec_settle_ms: u16,
    #[serde(default)]
    pub calibration: LedCalibration,
    pub events: EventOverlaySettings,
    #[serde(default)]
    pub automations: LightingAutomations,
    #[serde(default)]
    pub audio_device_id: Option<String>,
    /// Pushes RGB contrast, saturation, and peak brightness for maximum visual punch.
    #[serde(default)]
    pub overdrive_boost: bool,
    /// Dynamic software effect configuration for single-lit white backlights.
    #[serde(default)]
    pub white_fx: WhiteEffectSettings,
}

impl Default for EngineSettings {
    fn default() -> Self {
        Self {
            pace_mode: HidPaceMode::AutoPace,
            perceptual_gamma: 1.8,
            ec_settle_ms: 180,
            calibration: LedCalibration::default(),
            events: EventOverlaySettings::default(),
            automations: LightingAutomations::default(),
            audio_device_id: None,
            overdrive_boost: false,
            white_fx: WhiteEffectSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SmartTriggerSettings {
    pub on_battery_enabled: bool,
    pub on_battery_profile_id: Option<String>,
    pub sync_thermal_mode_enabled: bool,
    pub thermal_mode_links: HashMap<String, String>,
    pub paused: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyGroup {
    Wasd,
    Arrows,
    FRow,
    Numpad,
    Modifiers,
}

impl KeyGroup {
    pub fn label(self) -> &'static str {
        match self {
            Self::Wasd => "WASD",
            Self::Arrows => "Arrows",
            Self::FRow => "F-Row",
            Self::Numpad => "Numpad",
            Self::Modifiers => "Modifiers",
        }
    }

    pub const ALL: &'static [Self] = &[
        Self::Wasd,
        Self::Arrows,
        Self::FRow,
        Self::Numpad,
        Self::Modifiers,
    ];
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightingProfile {
    pub id: String,
    pub name: String,
    pub effect: EffectKind,
    pub brightness: u8,
    pub zones: [RgbColor; 4],
    #[serde(default)]
    pub per_key_colors: HashMap<u8, RgbColor>,
    #[serde(default)]
    pub params: EffectParams,
}

impl LightingProfile {
    pub fn off_profile() -> Self {
        Self {
            id: "off".to_string(),
            name: "Off".to_string(),
            effect: EffectKind::Static,
            brightness: 0,
            zones: [RgbColor::BLACK; 4],
            per_key_colors: HashMap::new(),
            params: EffectParams::default(),
        }
    }

    pub fn battery_native(zones: [RgbColor; 4]) -> Self {
        Self {
            id: "battery-native".to_string(),
            name: "Battery Native".to_string(),
            effect: EffectKind::HardwareNative,
            brightness: 60,
            zones,
            per_key_colors: HashMap::new(),
            params: EffectParams {
                native_mode: NativeMode::Static,
                ..Default::default()
            },
        }
    }

    /// Exactly 5 clean `Fn + Space` slots: `Off | Slot 1 | Slot 2 | Slot 3 | Slot 4`.
    pub fn default_slots() -> Vec<Self> {
        vec![
            Self::off_profile(),
            Self {
                id: "slot-1".to_string(),
                name: "Slot 1".to_string(),
                effect: EffectKind::Static,
                brightness: 90,
                zones: [RgbColor::ICE_WHITE; 4],
                per_key_colors: HashMap::new(),
                params: EffectParams {
                    color_1: RgbColor::ICE_WHITE,
                    ..Default::default()
                },
            },
            Self {
                id: "slot-2".to_string(),
                name: "Slot 2".to_string(),
                effect: EffectKind::Wave,
                brightness: 95,
                zones: [RgbColor::new(0x3B, 0x82, 0xF6); 4],
                per_key_colors: HashMap::new(),
                params: EffectParams {
                    wave_rainbow: true,
                    wave_direction: WaveDirection::Right,
                    speed: 0.9,
                    ..Default::default()
                },
            },
            Self {
                id: "slot-3".to_string(),
                name: "Slot 3".to_string(),
                effect: EffectKind::ScreenSync,
                brightness: 95,
                zones: [RgbColor::new(0x06, 0xB6, 0xD4); 4],
                per_key_colors: HashMap::new(),
                params: EffectParams {
                    screen_vibrance: 1.5,
                    screen_smoothness_ms: 100,
                    ..Default::default()
                },
            },
            Self {
                id: "slot-4".to_string(),
                name: "Slot 4".to_string(),
                effect: EffectKind::Music,
                brightness: 95,
                zones: [RgbColor::new(0x8B, 0x5C, 0xF6); 4],
                per_key_colors: HashMap::new(),
                params: EffectParams {
                    music_sensitivity: 1.0,
                    music_smoothness_ms: 140,
                    music_custom_color: false,
                    ..Default::default()
                },
            },
        ]
    }

    pub fn default_quick_slots() -> [String; 4] {
        [
            "slot-1".to_string(),
            "slot-2".to_string(),
            "slot-3".to_string(),
            "slot-4".to_string(),
        ]
    }

    pub fn to_lighting_state(&self, tier: KeyboardLightTier, badge: String) -> LightingState {
        let off = self.id == "off" || self.brightness == 0;
        LightingState {
            tier,
            controller_badge: badge,
            effect: if off { LightingEffect::Off } else { LightingEffect::Static },
            brightness: if off { 0 } else { self.brightness },
            speed: 2,
            zones: self.zones,
            white_level: if off {
                WhiteBacklightLevel::Off
            } else if self.brightness <= 50 {
                WhiteBacklightLevel::Low
            } else {
                WhiteBacklightLevel::High
            },
            sync_with_thermal_mode: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightingStore {
    pub schema_version: u32,
    pub active_id: String,
    pub quick_slots: [String; 4],
    pub profiles: Vec<LightingProfile>,
    pub settings: EngineSettings,
    #[serde(default)]
    pub custom_fn_space_codes: Vec<u32>,
    #[serde(default)]
    pub user_presets: Vec<LightingProfile>,
    #[serde(default)]
    pub favorite_colors: Vec<RgbColor>,
    #[serde(default)]
    pub pre_battery_active_id: Option<String>,
}

impl Default for LightingStore {
    fn default() -> Self {
        Self {
            schema_version: 3,
            active_id: "slot-1".to_string(),
            quick_slots: LightingProfile::default_quick_slots(),
            profiles: LightingProfile::default_slots(),
            settings: EngineSettings::default(),
            custom_fn_space_codes: Vec::new(),
            user_presets: Vec::new(),
            favorite_colors: Vec::new(),
            pre_battery_active_id: None,
        }
    }
}

impl LightingStore {
    pub fn active_profile(&self) -> LightingProfile {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_id)
            .cloned()
            .unwrap_or_else(|| {
                self.profiles
                    .get(1)
                    .or_else(|| self.profiles.first())
                    .cloned()
                    .unwrap_or_else(LightingProfile::off_profile)
            })
    }

    pub fn set_active(&mut self, id: &str) -> LightingProfile {
        if self.profiles.iter().any(|p| p.id == id) {
            self.active_id = id.to_string();
        }
        self.active_profile()
    }

    pub fn cycle_quick_slot(&mut self) -> LightingProfile {
        let order = ["off", "slot-1", "slot-2", "slot-3", "slot-4"];
        let next_idx = order
            .iter()
            .position(|&x| x == self.active_id)
            .map(|i| (i + 1) % order.len())
            .unwrap_or(1);
        let next_id = order[next_idx];
        self.set_active(next_id)
    }

    pub fn update_slot(&mut self, profile: LightingProfile) -> LightingProfile {
        if let Some(slot) = self.profiles.iter_mut().find(|p| p.id == profile.id) {
            *slot = profile.clone();
        } else {
            self.profiles.push(profile.clone());
        }
        self.active_id = profile.id.clone();
        profile
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AudioDeviceInfo {
    pub id: String,
    pub name: String,
}

/// 10 curated built-in lighting looks ready to load into any slot in 1 click.
pub fn builtin_presets() -> Vec<LightingProfile> {
    vec![
        LightingProfile {
            id: "builtin-cinema-ambilight".to_string(),
            name: "Cinema Ambilight".to_string(),
            effect: EffectKind::ScreenSync,
            brightness: 95,
            zones: [RgbColor::new(0x06, 0xB6, 0xD4); 4],
            per_key_colors: HashMap::new(),
            params: EffectParams {
                screen_vibrance: 1.6,
                screen_smoothness_ms: 120,
                screen_capture_area: CaptureArea::CinemaCrop,
                screen_floor: 0.0,
                ..Default::default()
            },
        },
        LightingProfile {
            id: "builtin-bass-reactor".to_string(),
            name: "Bass Reactor".to_string(),
            effect: EffectKind::Music,
            brightness: 95,
            zones: [RgbColor::new(0xFF, 0x2B, 0xD6); 4],
            per_key_colors: HashMap::new(),
            params: EffectParams {
                music_mode: MusicMode::CenterShockwave,
                theme: ColorTheme::CyberNeon,
                music_sensitivity: 1.2,
                ..Default::default()
            },
        },
        LightingProfile {
            id: "builtin-obsidian-aurora".to_string(),
            name: "Obsidian Aurora".to_string(),
            effect: EffectKind::Aurora,
            brightness: 90,
            zones: [RgbColor::new(0x7D, 0xD3, 0xFC); 4],
            per_key_colors: HashMap::new(),
            params: EffectParams {
                theme: ColorTheme::ObsidianIce,
                speed: 0.7,
                aurora_contrast: 1.3,
                ..Default::default()
            },
        },
        LightingProfile {
            id: "builtin-ice-studio".to_string(),
            name: "Ice Studio".to_string(),
            effect: EffectKind::Static,
            brightness: 85,
            zones: [RgbColor::ICE_WHITE; 4],
            per_key_colors: HashMap::new(),
            params: EffectParams {
                color_1: RgbColor::ICE_WHITE,
                ..Default::default()
            },
        },
        LightingProfile {
            id: "builtin-cyber-wave".to_string(),
            name: "Cyber Wave".to_string(),
            effect: EffectKind::Wave,
            brightness: 95,
            zones: [RgbColor::new(0x00, 0xF0, 0xFF); 4],
            per_key_colors: HashMap::new(),
            params: EffectParams {
                theme: ColorTheme::CyberNeon,
                wave_direction: WaveDirection::Right,
                ..Default::default()
            },
        },
        LightingProfile {
            id: "builtin-crimson-typing".to_string(),
            name: "Crimson Typing".to_string(),
            effect: EffectKind::Reactive,
            brightness: 95,
            zones: [RgbColor::new(0xDC, 0x14, 0x3C); 4],
            per_key_colors: HashMap::new(),
            params: EffectParams {
                reactive_style: ReactiveStyle::ZoneRipple,
                theme: ColorTheme::CrimsonEmber,
                reactive_base_glow: 0.12,
                reactive_fade_ms: 450,
                ..Default::default()
            },
        },
        LightingProfile {
            id: "builtin-ember-hearth".to_string(),
            name: "Ember Hearth".to_string(),
            effect: EffectKind::Fire,
            brightness: 90,
            zones: [RgbColor::new(0xFF, 0x55, 0x00); 4],
            per_key_colors: HashMap::new(),
            params: EffectParams {
                speed: 0.8,
                ..Default::default()
            },
        },
        LightingProfile {
            id: "builtin-stealth-night".to_string(),
            name: "Stealth Night".to_string(),
            effect: EffectKind::Static,
            brightness: 25,
            zones: [RgbColor::new(0x1E, 0x3A, 0x8A); 4],
            per_key_colors: HashMap::new(),
            params: EffectParams {
                color_1: RgbColor::new(0x1E, 0x3A, 0x8A),
                ..Default::default()
            },
        },
        LightingProfile {
            id: "builtin-thermal-guard".to_string(),
            name: "Thermal Guard".to_string(),
            effect: EffectKind::Thermal,
            brightness: 90,
            zones: [RgbColor::new(0x1D, 0x4E, 0xD8); 4],
            per_key_colors: HashMap::new(),
            params: EffectParams {
                thermal_source: ThermalSource::Max,
                ..Default::default()
            },
        },
        LightingProfile {
            id: "builtin-battery-saver".to_string(),
            name: "Battery Saver".to_string(),
            effect: EffectKind::HardwareNative,
            brightness: 40,
            zones: [RgbColor::ICE_WHITE; 4],
            per_key_colors: HashMap::new(),
            params: EffectParams {
                native_mode: NativeMode::Static,
                ..Default::default()
            },
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightingLiveFrame {
    pub zones: [RgbColor; 4],
    pub strip_24: Vec<RgbColor>,
    #[serde(default)]
    pub key_colors: Vec<RgbColor>,
    pub commit_ms: f32,
    pub effective_hz: u32,
    pub active_overlay: Option<String>,
    pub idle_dimmed: bool,
    pub audio_bands: [f32; 4],
    #[serde(default)]
    pub audio_beat: f32,
    #[serde(default)]
    pub audio_device_name: String,
    #[serde(default)]
    pub audio_devices: Vec<AudioDeviceInfo>,
    #[serde(default)]
    pub screen_sync_sample: Option<[RgbColor; 4]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightingState {
    pub tier: KeyboardLightTier,
    pub controller_badge: String,
    pub effect: LightingEffect,
    pub brightness: u8,
    pub speed: u8,
    pub zones: [RgbColor; 4],
    pub white_level: WhiteBacklightLevel,
    pub sync_with_thermal_mode: bool,
}

impl Default for LightingState {
    fn default() -> Self {
        Self {
            tier: KeyboardLightTier::Unavailable,
            controller_badge: "No Controller Detected".to_string(),
            effect: LightingEffect::Static,
            brightness: 80,
            speed: 2,
            zones: [RgbColor::ICE_WHITE; 4],
            white_level: WhiteBacklightLevel::Low,
            sync_with_thermal_mode: false,
        }
    }
}

#[async_trait]
pub trait KeyboardLightProvider: Send + Sync {
    fn tier(&self) -> KeyboardLightTier;
    fn controller_badge(&self) -> String;
    fn is_supported(&self) -> bool;
    async fn get_state(&self) -> HwResult<LightingState>;
    async fn apply_state(&self, state: &LightingState) -> HwResult<()>;
    async fn set_white_level(&self, level: WhiteBacklightLevel) -> HwResult<()>;
}
