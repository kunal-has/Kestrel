//! Atomic schema-v3 lighting store persistence in `%APPDATA%\Kestrel\lighting_profiles.json`.
//! Preserves user-learned `Fn + Space` BIOS codes when migrating from older schemas.

use std::fs;
use std::path::PathBuf;

use hw_core::{LightingProfile, LightingStore};

fn store_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .map(|dir| PathBuf::from(dir).join("Kestrel").join("lighting_profiles.json"))
}

const MAX_STORE_BYTES: u64 = 1024 * 1024;

pub fn load_lighting_store() -> LightingStore {
    let Some(path) = store_path() else {
        return LightingStore::default();
    };
    let Ok(meta) = fs::metadata(&path) else {
        return LightingStore::default();
    };
    if meta.len() > MAX_STORE_BYTES {
        return LightingStore::default();
    }
    let Ok(raw) = fs::read_to_string(&path) else {
        return LightingStore::default();
    };

    // Preserve learned Fn + Space codes even if migrating from schema v2 -> v3.
    let preserved_codes: Vec<u32> = serde_json::from_str::<serde_json::Value>(&raw)
        .ok()
        .and_then(|v| v.get("custom_fn_space_codes").cloned())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();

    let Ok(mut store) = serde_json::from_str::<LightingStore>(&raw) else {
        return LightingStore {
            custom_fn_space_codes: preserved_codes,
            ..Default::default()
        };
    };
    if store.schema_version != 3 || store.profiles.len() < 5 {
        return LightingStore {
            custom_fn_space_codes: preserved_codes,
            ..Default::default()
        };
    }
    for def in LightingProfile::default_slots() {
        if !store.profiles.iter().any(|p| p.id == def.id) {
            store.profiles.push(def);
        }
    }
    if !store.profiles.iter().any(|p| p.id == store.active_id) {
        store.active_id = "slot-1".to_string();
    }
    if store.settings.events.crossfade_ms == 280 {
        store.settings.events.crossfade_ms = 350;
    }
    store
}

pub fn save_lighting_store(store: &LightingStore) -> Result<(), String> {
    let Some(path) = store_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())
}
