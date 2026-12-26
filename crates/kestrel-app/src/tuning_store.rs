//! Bounded atomic persistence for safe GPU tuning profiles & 3 quick slots (`%APPDATA%\Kestrel\tuning.json`).

use std::fs;
use std::path::PathBuf;

use hw_core::GpuTuningProfile;
use serde::{Deserialize, Serialize};

const MAX_TUNING_BYTES: u64 = 16 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TuningStore {
    #[serde(default)]
    pub active: GpuTuningProfile,
    #[serde(default)]
    pub slots: [Option<GpuTuningProfile>; 3],
}

fn tuning_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("Kestrel").join("tuning.json"))
}

pub fn load_tuning_store() -> TuningStore {
    let Some(path) = tuning_path() else {
        return TuningStore::default();
    };
    let Ok(meta) = fs::metadata(&path) else {
        return TuningStore::default();
    };
    if meta.len() > MAX_TUNING_BYTES {
        return TuningStore::default();
    }
    let Ok(raw) = fs::read_to_string(&path) else {
        return TuningStore::default();
    };
    if let Ok(mut st) = serde_json::from_str::<TuningStore>(&raw) {
        st.active = st.active.sanitized(None);
        for slot in &mut st.slots {
            *slot = slot.take().map(|p| p.sanitized(None));
        }
        return st;
    }
    // Backwards compatible with single-profile JSON from v0.1.5 draft
    serde_json::from_str::<GpuTuningProfile>(&raw)
        .map(|p| TuningStore {
            active: p.sanitized(None),
            slots: [None, None, None],
        })
        .unwrap_or_default()
}

pub fn save_tuning_store(store: &TuningStore) -> Result<(), String> {
    let Some(path) = tuning_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut safe = store.clone();
    safe.active = safe.active.sanitized(None);
    for slot in &mut safe.slots {
        *slot = slot.take().map(|p| p.sanitized(None));
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(&safe).map_err(|e| e.to_string())?;
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

pub fn load_tuning_profile() -> GpuTuningProfile {
    load_tuning_store().active
}

pub fn save_tuning_profile(profile: &GpuTuningProfile) -> Result<(), String> {
    let mut st = load_tuning_store();
    st.active = profile.clone().sanitized(None);
    save_tuning_store(&st)
}
