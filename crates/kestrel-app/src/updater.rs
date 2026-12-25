//! Built-in software updater backed by Windows `curl.exe` and `serde_json`.
//! Checks for newer releases, validates the downloaded PE (`MZ`) binary,
//! performs an atomic in-place upgrade, and restarts Kestrel automatically.

use std::path::{Path, PathBuf};

use hw_core::silent_command;
use serde::{Deserialize, Serialize};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const OFFICIAL_UPDATE_REPO: &str = "kunal-has/Kestrel";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdaterConfig {
    pub auto_check: bool,
}

impl Default for UpdaterConfig {
    fn default() -> Self {
        Self { auto_check: true }
    }
}

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub title: String,
    pub notes: String,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    pub asset_is_installer: bool,
}

#[derive(Debug, Clone)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate { checked_tag: String },
    Available(ReleaseInfo),
    Downloading,
    ReadyToRestart { message: String },
    Error(String),
}

fn config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Kestrel").join("updater.json")
}

pub fn load_updater_config() -> UpdaterConfig {
    let p = config_path();
    let Ok(raw) = std::fs::read_to_string(&p) else {
        return UpdaterConfig::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_updater_config(cfg: &UpdaterConfig) -> Result<(), String> {
    let p = config_path();
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create updater config dir: {e}"))?;
    }
    let json =
        serde_json::to_string_pretty(cfg).map_err(|e| format!("serialize updater config: {e}"))?;
    std::fs::write(&p, json).map_err(|e| format!("write updater config: {e}"))
}

/// Parses `"v0.1.2"` or `"0.1.2-beta"` into `(major, minor, patch)`.
pub fn parse_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(remote: &str, current: &str) -> bool {
    match (parse_semver(remote), parse_semver(current)) {
        (Some(r), Some(c)) => r > c,
        _ => false,
    }
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

/// Checks for the latest official Kestrel release.
pub fn check_latest_release() -> Result<UpdateStatus, String> {
    let url = format!("https://api.github.com/repos/{OFFICIAL_UPDATE_REPO}/releases/latest");
    let out = silent_command("curl.exe")
        .args([
            "-fsSL",
            "--max-time",
            "12",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: Kestrel/{CURRENT_VERSION}"),
            &url,
        ])
        .output()
        .map_err(|_| "Unable to check for updates right now".to_string())?;

    if !out.status.success() {
        return Err("Couldn't reach the update server — check your internet connection".to_string());
    }

    let rel: GhRelease = serde_json::from_slice(&out.stdout)
        .map_err(|_| "Received an invalid update manifest".to_string())?;

    if !is_newer_version(&rel.tag_name, CURRENT_VERSION) {
        return Ok(UpdateStatus::UpToDate {
            checked_tag: rel.tag_name,
        });
    }

    // Prefer standalone `Kestrel.exe` for instant silent in-place atomic upgrade + auto-restart;
    // fall back to the Setup installer only if no standalone executable asset is published.
    let portable_asset = rel.assets.iter().find(|a| {
        let low = a.name.to_ascii_lowercase();
        low.ends_with(".exe")
            && low.contains("kestrel")
            && !low.contains("setup")
            && !low.contains("installer")
    });
    let installer_asset = rel.assets.iter().find(|a| {
        let low = a.name.to_ascii_lowercase();
        low.ends_with(".exe") && (low.contains("setup") || low.contains("installer"))
    });
    let (asset_name, asset_url, asset_is_installer) = if let Some(a) = portable_asset {
        (Some(a.name.clone()), Some(a.browser_download_url.clone()), false)
    } else if let Some(a) = installer_asset {
        (Some(a.name.clone()), Some(a.browser_download_url.clone()), true)
    } else {
        (None, None, false)
    };

    let version = rel.tag_name.trim_start_matches(['v', 'V']).to_string();
    let title = rel
        .name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("Kestrel v{version}"));
    let notes = rel
        .body
        .unwrap_or_default()
        .lines()
        .take(6)
        .collect::<Vec<_>>()
        .join("\n");

    Ok(UpdateStatus::Available(ReleaseInfo {
        tag_name: rel.tag_name,
        title,
        notes,
        asset_name,
        asset_url,
        asset_is_installer,
    }))
}

/// Downloads the verified binary, installs it silently in place, and restarts Kestrel.
pub fn download_and_install(release: &ReleaseInfo) -> Result<String, String> {
    let url = release
        .asset_url
        .as_deref()
        .ok_or_else(|| "Update package is temporarily unavailable".to_string())?;
    if !url.starts_with("https://github.com/")
        && !url.starts_with("https://objects.githubusercontent.com/")
        && !url.starts_with("https://release-assets.githubusercontent.com/")
    {
        return Err("Refusing update download from untrusted host".to_string());
    }
    let name = release
        .asset_name
        .as_deref()
        .unwrap_or("Kestrel-Update.exe");

    let temp_dir = std::env::temp_dir().join("KestrelUpdate");
    std::fs::create_dir_all(&temp_dir).map_err(|e| format!("prepare update folder: {e}"))?;
    let safe_name: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    let dest = temp_dir.join(if safe_name.ends_with(".exe") {
        safe_name
    } else {
        "Kestrel-Update.exe".to_string()
    });
    let _ = std::fs::remove_file(&dest);

    let out = silent_command("curl.exe")
        .args([
            "-fsSL",
            "--max-time",
            "120",
            "-H",
            &format!("User-Agent: Kestrel/{CURRENT_VERSION}"),
            "-o",
            &dest.to_string_lossy(),
            url,
        ])
        .output()
        .map_err(|_| "Update download failed".to_string())?;

    if !out.status.success() {
        return Err("Update download failed — check your internet connection".to_string());
    }

    validate_pe_executable(&dest)?;

    if release.asset_is_installer {
        std::process::Command::new(&dest)
            .args([
                "/VERYSILENT",
                "/CLOSEAPPLICATIONS",
                "/RESTARTAPPLICATIONS",
                "/SUPPRESSMSGBOXES",
            ])
            .spawn()
            .map_err(|e| format!("Failed to start update installer: {e}"))?;
        Ok(format!(
            "Installing {} and restarting Kestrel...",
            release.tag_name
        ))
    } else {
        // Atomic in-place binary swap (works for both installed and portable Kestrel.exe)
        // followed by spawning the updated binary which waits for this PID to exit cleanly.
        let cur_exe =
            std::env::current_exe().map_err(|e| format!("locate running exe: {e}"))?;
        let backup = cur_exe.with_extension("prev.exe");
        let _ = std::fs::remove_file(&backup);
        std::fs::rename(&cur_exe, &backup)
            .map_err(|e| format!("Unable to replace Kestrel executable: {e}"))?;
        if let Err(e) = std::fs::copy(&dest, &cur_exe) {
            let _ = std::fs::rename(&backup, &cur_exe);
            return Err(format!("Failed to install updated Kestrel: {e}"));
        }
        let _ = std::fs::remove_file(&dest);
        std::process::Command::new(&cur_exe)
            .args(["--wait-pid", &std::process::id().to_string()])
            .spawn()
            .map_err(|e| format!("Failed to restart Kestrel: {e}"))?;
        Ok(format!(
            "Updated to {} — restarting Kestrel...",
            release.tag_name
        ))
    }
}

fn validate_pe_executable(path: &Path) -> Result<(), String> {
    use std::io::Read;

    let meta = std::fs::metadata(path).map_err(|e| format!("stat download: {e}"))?;
    if meta.len() < 1_000_000 {
        return Err("Downloaded update is incomplete or corrupted".to_string());
    }
    let mut file = std::fs::File::open(path).map_err(|e| format!("open download: {e}"))?;
    let mut magic = [0u8; 2];
    file.read_exact(&mut magic)
        .map_err(|e| format!("read download header: {e}"))?;
    if &magic != b"MZ" {
        return Err("Downloaded update is not a valid Windows executable".to_string());
    }
    Ok(())
}

/// Cleans up the previous binary left over from a completed in-place self-update.
pub fn cleanup_previous_update_backup() {
    if let Ok(cur_exe) = std::env::current_exe() {
        let backup = cur_exe.with_extension("prev.exe");
        if backup.exists() {
            let _ = std::fs::remove_file(backup);
        }
    }
}

/// Opens the author's GitHub profile in the default browser via `ShellExecuteW`.
pub fn open_author_profile() {
    #[cfg(windows)]
    {
        use windows::core::{w, PCWSTR};
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                w!("https://github.com/kunal-has"),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        }
    }
}
