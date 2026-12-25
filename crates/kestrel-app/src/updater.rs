//! Zero-bloat GitHub Releases Auto-Updater:
//! - Uses Windows native `curl.exe` (`CREATE_NO_WINDOW`) + `serde_json` (0 extra crates / 0 extra RAM)
//! - Queries `https://api.github.com/repos/<owner>/<repo>/releases/latest`
//! - Compares semver cleanly against `env!("CARGO_PKG_VERSION")`
//! - Validates downloaded PE binaries (`MZ` header + size check) before launching Setup or atomic swap.

use std::path::{Path, PathBuf};

use hw_core::silent_command;
use serde::{Deserialize, Serialize};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_GITHUB_REPO: &str = "kunal-has/Kestrel";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdaterConfig {
    pub repo: String,
    pub auto_check: bool,
}

impl Default for UpdaterConfig {
    fn default() -> Self {
        Self {
            repo: DEFAULT_GITHUB_REPO.to_string(),
            auto_check: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub title: String,
    pub notes: String,
    pub html_url: String,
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
    Downloading { asset_name: String },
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
    let mut cfg: UpdaterConfig = serde_json::from_str(&raw).unwrap_or_default();
    if cfg.repo.trim().is_empty() {
        cfg.repo = DEFAULT_GITHUB_REPO.to_string();
    }
    cfg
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

fn sanitize_repo(raw: &str) -> Result<String, String> {
    let cleaned = raw
        .trim()
        .trim_start_matches("https://github.com/")
        .trim_start_matches("http://github.com/")
        .trim_end_matches('/')
        .trim_end_matches(".git");
    let mut parts = cleaned.split('/');
    let owner = parts.next().unwrap_or("");
    let repo = parts.next().unwrap_or("");
    if owner.is_empty()
        || repo.is_empty()
        || parts.next().is_some()
        || !owner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
        || !repo
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err("Invalid GitHub repo format — expected 'owner/repo'".to_string());
    }
    Ok(format!("{owner}/{repo}"))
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
    html_url: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

/// Checks GitHub Releases API for the latest release of `repo` (`owner/repo`).
pub fn check_latest_release(repo: &str) -> Result<UpdateStatus, String> {
    let clean_repo = sanitize_repo(repo)?;
    let url = format!("https://api.github.com/repos/{clean_repo}/releases/latest");
    let out = silent_command("curl.exe")
        .args([
            "-fsSL",
            "--max-time",
            "12",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: Kestrel-Updater/{CURRENT_VERSION}"),
            &url,
        ])
        .output()
        .map_err(|e| format!("Failed to invoke Windows curl.exe: {e}"))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if err.contains("404") {
            return Err(format!("No GitHub release found yet for '{clean_repo}'"));
        }
        return Err(if err.is_empty() {
            "GitHub API request failed (check internet connection)".to_string()
        } else {
            format!("GitHub update check failed: {err}")
        });
    }

    let rel: GhRelease = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("Invalid GitHub release JSON: {e}"))?;

    if !is_newer_version(&rel.tag_name, CURRENT_VERSION) {
        return Ok(UpdateStatus::UpToDate {
            checked_tag: rel.tag_name,
        });
    }

    // Prefer dedicated Setup installer (`*Setup*.exe`), fallback to portable `Kestrel*.exe`.
    let installer_asset = rel.assets.iter().find(|a| {
        let low = a.name.to_ascii_lowercase();
        low.ends_with(".exe") && (low.contains("setup") || low.contains("installer"))
    });
    let portable_asset = rel.assets.iter().find(|a| {
        let low = a.name.to_ascii_lowercase();
        low.ends_with(".exe") && low.contains("kestrel")
    });
    let (asset_name, asset_url, asset_is_installer) = if let Some(a) = installer_asset {
        (Some(a.name.clone()), Some(a.browser_download_url.clone()), true)
    } else if let Some(a) = portable_asset {
        (Some(a.name.clone()), Some(a.browser_download_url.clone()), false)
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
        html_url: rel.html_url,
        asset_name,
        asset_url,
        asset_is_installer,
    }))
}

/// Downloads the verified `.exe` asset and either launches the Setup installer or atomically
/// swaps portable `Kestrel.exe` and spawns the updated binary.
pub fn download_and_install(release: &ReleaseInfo) -> Result<String, String> {
    let url = release
        .asset_url
        .as_deref()
        .ok_or_else(|| "Release has no downloadable .exe asset — open release page instead".to_string())?;
    let name = release
        .asset_name
        .as_deref()
        .unwrap_or("Kestrel-Update.exe");

    let temp_dir = std::env::temp_dir().join("KestrelUpdate");
    std::fs::create_dir_all(&temp_dir).map_err(|e| format!("create temp dir: {e}"))?;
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
            &format!("User-Agent: Kestrel-Updater/{CURRENT_VERSION}"),
            "-o",
            &dest.to_string_lossy(),
            url,
        ])
        .output()
        .map_err(|e| format!("download failed: {e}"))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!("Download failed: {err}"));
    }

    validate_pe_executable(&dest)?;

    if release.asset_is_installer {
        // Launch Inno Setup installer cleanly; caller will restore fans & exit Kestrel.
        std::process::Command::new(&dest)
            .arg("/CLOSEAPPLICATIONS")
            .spawn()
            .map_err(|e| format!("Failed to launch installer: {e}"))?;
        Ok(format!(
            "Installer launched for {} — Kestrel will close to complete the upgrade.",
            release.tag_name
        ))
    } else {
        // Atomic self-swap for portable Kestrel.exe
        let cur_exe =
            std::env::current_exe().map_err(|e| format!("locate running exe: {e}"))?;
        let backup = cur_exe.with_extension("prev.exe");
        let _ = std::fs::remove_file(&backup);
        std::fs::rename(&cur_exe, &backup)
            .map_err(|e| format!("rename current exe failed (try running as Admin): {e}"))?;
        if let Err(e) = std::fs::copy(&dest, &cur_exe) {
            let _ = std::fs::rename(&backup, &cur_exe);
            return Err(format!("copy updated exe failed: {e}"));
        }
        std::process::Command::new(&cur_exe)
            .spawn()
            .map_err(|e| format!("launch updated Kestrel failed: {e}"))?;
        Ok(format!(
            "Updated to {} — launching new Kestrel now.",
            release.tag_name
        ))
    }
}

fn validate_pe_executable(path: &Path) -> Result<(), String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("stat download: {e}"))?;
    if meta.len() < 1_000_000 {
        return Err("Downloaded file is too small to be a valid Kestrel executable".to_string());
    }
    let bytes = std::fs::read(path).map_err(|e| format!("read download: {e}"))?;
    if bytes.len() < 2 || &bytes[0..2] != b"MZ" {
        return Err("Downloaded file is not a valid Windows PE executable".to_string());
    }
    Ok(())
}

/// Opens a GitHub URL in the user's default browser cleanly.
pub fn open_url_in_browser(url: &str) {
    if url.starts_with("https://github.com/") {
        let _ = silent_command("cmd.exe")
            .args(["/C", "start", "", url])
            .spawn();
    }
}
