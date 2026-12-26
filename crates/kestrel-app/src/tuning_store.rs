//! Bounded atomic persistence for safe GPU tuning profiles (`%APPDATA%\Kestrel\tuning.json`).

use std::fs;
use std::path::PathBuf;

use hw_core::GpuTuningProfile;

const MAX_TUNING_BYTES: u64 = 16 * 1024;

fn tuning_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("Kestrel").join("tuning.json"))
}

pub fn load_tuning_profile() -> GpuTuningProfile {
    let Some(path) = tuning_path() else {
        return GpuTuningProfile::default();
    };
    let Ok(meta) = fs::metadata(&path) else {
        return GpuTuningProfile::default();
    };
    if meta.len() > MAX_TUNING_BYTES {
        return GpuTuningProfile::default();
    }
    let Ok(raw) = fs::read_to_string(&path) else {
        return GpuTuningProfile::default();
    };
    serde_json::from_str::<GpuTuningProfile>(&raw)
        .map(|p| p.sanitized(None))
        .unwrap_or_default()
}

pub fn save_tuning_profile(profile: &GpuTuningProfile) -> Result<(), String> {
    let Some(path) = tuning_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let safe = profile.clone().sanitized(None);
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(&safe).map_err(|e| e.to_string())?;
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())
}
