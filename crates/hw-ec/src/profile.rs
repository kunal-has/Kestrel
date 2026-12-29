use std::fs;
use std::path::Path;

use hw_core::{HwError, HwResult, SmbiosInfo, CPU_SAFETY_TEMP_C, GPU_SAFETY_TEMP_C};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EcProfileMatch {
    #[serde(default)]
    pub system_family_contains: Vec<String>,
    #[serde(default)]
    pub product_name_contains: Vec<String>,
    #[serde(default)]
    pub bios_prefix: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RpmEndianness {
    #[default]
    Little,
    Big,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcRegisters {
    pub cpu_temp: u8,
    pub gpu_temp: Option<u8>,
    pub fan1_rpm_low: u8,
    pub fan1_rpm_high: u8,
    pub fan2_rpm_low: Option<u8>,
    pub fan2_rpm_high: Option<u8>,
    pub fan1_duty_write: Option<u8>,
    pub fan2_duty_write: Option<u8>,
    pub fan_mode_select: Option<u8>,
    #[serde(default)]
    pub fan_mode_auto_value: u8,
    #[serde(default = "default_manual_value")]
    pub fan_mode_manual_value: u8,
    #[serde(default)]
    pub rpm_endianness: RpmEndianness,
    #[serde(default = "default_rpm_scale")]
    pub rpm_scale: f32,
    #[serde(default)]
    pub duty_min: u8,
    #[serde(default = "default_duty_max")]
    pub duty_max: u8,
}

fn default_manual_value() -> u8 {
    1
}

fn default_rpm_scale() -> f32 {
    1.0
}

fn default_duty_max() -> u8 {
    100
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcSafetyConfig {
    pub cpu_force_max_c: u8,
    pub gpu_force_max_c: u8,
    pub allow_zero_rpm: bool,
    #[serde(default)]
    pub write_enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EcFanProtocol {
    #[default]
    GenericDutyByte,
    ThinkPad0x2F,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcProfile {
    pub profile_id: String,
    pub display_name: String,
    #[serde(default)]
    pub verified: bool,
    #[serde(default)]
    pub protocol: EcFanProtocol,
    #[serde(rename = "match")]
    pub match_rule: EcProfileMatch,
    pub ec_module: String,
    pub registers: EcRegisters,
    pub safety: EcSafetyConfig,
}

impl EcProfile {
    /// Clamps safety policy so external JSON profiles can never weaken thermal limits.
    pub fn validate(&mut self) -> HwResult<()> {
        if self.profile_id.trim().is_empty() {
            return Err(HwError::Profile("profile_id must not be empty".to_string()));
        }
        let lower_mod = self.ec_module.to_ascii_lowercase();
        if lower_mod.contains("winring") {
            return Err(HwError::SafetyViolation(
                "WinRing0 modules are permanently forbidden; PawnIO bytecode modules only"
                    .to_string(),
            ));
        }
        if self.ec_module.contains('/')
            || self.ec_module.contains('\\')
            || self.ec_module.contains("..")
            || !lower_mod.ends_with(".bin")
        {
            return Err(HwError::Profile(format!(
                "ec_module '{}' must be a plain filename ending in .bin",
                self.ec_module
            )));
        }
        if self.registers.rpm_scale <= 0.0 || !self.registers.rpm_scale.is_finite() {
            return Err(HwError::Profile(
                "rpm_scale must be a positive finite number".to_string(),
            ));
        }
        self.safety.cpu_force_max_c = self.safety.cpu_force_max_c.clamp(60, CPU_SAFETY_TEMP_C);
        self.safety.gpu_force_max_c = self.safety.gpu_force_max_c.clamp(60, GPU_SAFETY_TEMP_C);

        // Unverified profiles can never perform EC register writes.
        if !self.verified {
            self.safety.write_enabled = false;
        }
        Ok(())
    }

    pub fn matches_smbios(&self, smbios: &SmbiosInfo) -> bool {
        let has_any_rule = !self.match_rule.system_family_contains.is_empty()
            || !self.match_rule.product_name_contains.is_empty()
            || !self.match_rule.bios_prefix.is_empty();
        if !has_any_rule {
            return false;
        }

        let family_up = smbios.system_family.to_ascii_uppercase();
        let model_up = smbios.model.to_ascii_uppercase();
        let bios_up = smbios.bios_version.to_ascii_uppercase();

        let family_ok = self.match_rule.system_family_contains.is_empty()
            || self
                .match_rule
                .system_family_contains
                .iter()
                .any(|s| family_up.contains(&s.to_ascii_uppercase()));
        let model_ok = self.match_rule.product_name_contains.is_empty()
            || self
                .match_rule
                .product_name_contains
                .iter()
                .any(|s| model_up.contains(&s.to_ascii_uppercase()));
        let bios_ok = self.match_rule.bios_prefix.is_empty()
            || self
                .match_rule
                .bios_prefix
                .iter()
                .any(|s| bios_up.starts_with(&s.to_ascii_uppercase()));

        family_ok && model_ok && bios_ok
    }

    pub fn decode_rpm(&self, low_byte: u8, high_byte: u8) -> u32 {
        let raw = match self.registers.rpm_endianness {
            RpmEndianness::Little => u16::from_le_bytes([low_byte, high_byte]),
            RpmEndianness::Big => u16::from_be_bytes([low_byte, high_byte]),
        };
        (raw as f32 * self.registers.rpm_scale).round().max(0.0) as u32
    }
}

/// Loads and validates all `*.json` EC profiles (skipping `schema.json`).
pub fn load_profiles_from_dir(dir: &Path) -> HwResult<Vec<EcProfile>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut profiles = Vec::new();
    let entries = fs::read_dir(dir).map_err(|e| HwError::Profile(e.to_string()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if file_name.eq_ignore_ascii_case("schema.json") {
            continue;
        }
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.len() > 256 * 1024 {
            continue;
        }
        let content = fs::read_to_string(&path).map_err(|e| HwError::Profile(e.to_string()))?;
        let mut profile: EcProfile =
            serde_json::from_str(&content).map_err(|e| HwError::Profile(format!("{file_name}: {e}")))?;
        profile.validate()?;
        profiles.push(profile);
    }
    Ok(profiles)
}

/// Returns the first validated external EC profile matching the probed SMBIOS strings.
pub fn match_profile(profiles: &[EcProfile], smbios: &SmbiosInfo) -> Option<EcProfile> {
    profiles
        .iter()
        .find(|p| p.verified && p.matches_smbios(smbios))
        .or_else(|| profiles.iter().find(|p| p.matches_smbios(smbios)))
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_winring0_module() {
        let mut p = EcProfile {
            profile_id: "bad".to_string(),
            display_name: "Bad".to_string(),
            verified: false,
            protocol: EcFanProtocol::GenericDutyByte,
            match_rule: EcProfileMatch::default(),
            ec_module: "WinRing0x64.sys".to_string(),
            registers: EcRegisters {
                cpu_temp: 0xB6,
                gpu_temp: None,
                fan1_rpm_low: 0xFE,
                fan1_rpm_high: 0xFF,
                fan2_rpm_low: None,
                fan2_rpm_high: None,
                fan1_duty_write: None,
                fan2_duty_write: None,
                fan_mode_select: None,
                fan_mode_auto_value: 0,
                fan_mode_manual_value: 1,
                rpm_endianness: RpmEndianness::Little,
                rpm_scale: 1.0,
                duty_min: 0,
                duty_max: 100,
            },
            safety: EcSafetyConfig {
                cpu_force_max_c: 99,
                gpu_force_max_c: 99,
                allow_zero_rpm: false,
                write_enabled: true,
            },
        };
        assert!(matches!(p.validate(), Err(HwError::SafetyViolation(_))));
    }
}
