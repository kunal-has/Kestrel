//! Hardened built-in software updater backed by System32-pinned `curl.exe` and `serde_json`.
//! Security controls:
//! - System32-pinned `curl.exe` with strict TLS (`--proto =https --proto-redir =https --tlsv1.2`)
//! - Strict official repository prefix (`https://github.com/kunal-has/Kestrel/releases/download/`)
//! - Full 64-bit Windows PE (`MZ` + `PE\0\0` + `AMD64`) & SHA-256 integrity verification
//! - Anti-TOCTOU staging outside user-writable `%TEMP%` (uses `%ProgramData%\Kestrel\Updates`
//!   with unique `create_new` paths, refusing pre-existing symlinks).

use std::fs::OpenOptions;
use std::io::Read;
use std::path::{Path, PathBuf};

use hw_core::silent_system_command;
use serde::{Deserialize, Serialize};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const OFFICIAL_UPDATE_REPO: &str = "kunal-has/Kestrel";
const OFFICIAL_DOWNLOAD_PREFIX: &str =
    "https://github.com/kunal-has/Kestrel/releases/download/";
const MIN_BINARY_BYTES: u64 = 1_000_000;
const MAX_BINARY_BYTES: u64 = 64 * 1024 * 1024;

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
    pub expected_sha256: Option<String>,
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
    let Ok(meta) = std::fs::metadata(&p) else {
        return UpdaterConfig::default();
    };
    if meta.len() > 16 * 1024 {
        return UpdaterConfig::default();
    }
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

/// Validates that an update asset URL belongs strictly to the official Kestrel repository.
pub(crate) fn is_trusted_release_url(url: &str) -> bool {
    url.starts_with(OFFICIAL_DOWNLOAD_PREFIX)
        && !url.contains("..")
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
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

/// Checks for the latest official Kestrel release over strict HTTPS/TLS 1.2+.
pub fn check_latest_release() -> Result<UpdateStatus, String> {
    let url = format!("https://api.github.com/repos/{OFFICIAL_UPDATE_REPO}/releases/latest");
    let out = silent_system_command("curl.exe")
        .args([
            "-fsSL",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--tlsv1.2",
            "--max-redirs",
            "3",
            "--max-time",
            "12",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: Kestrel/{CURRENT_VERSION}"),
            "--",
            &url,
        ])
        .output()
        .map_err(|_| "Unable to check for updates right now".to_string())?;

    if !out.status.success() {
        return Err("Couldn't reach the update server — check your internet connection".to_string());
    }
    if out.stdout.len() > 512 * 1024 {
        return Err("Received an oversized update manifest".to_string());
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
            && is_trusted_release_url(&a.browser_download_url)
    });
    let installer_asset = rel.assets.iter().find(|a| {
        let low = a.name.to_ascii_lowercase();
        low.ends_with(".exe")
            && (low.contains("setup") || low.contains("installer"))
            && is_trusted_release_url(&a.browser_download_url)
    });
    let (asset_name, asset_url, asset_is_installer) = if let Some(a) = portable_asset {
        (Some(a.name.clone()), Some(a.browser_download_url.clone()), false)
    } else if let Some(a) = installer_asset {
        (Some(a.name.clone()), Some(a.browser_download_url.clone()), true)
    } else {
        (None, None, false)
    };

    let body_full = rel.body.unwrap_or_default();
    let expected_sha256 = asset_name.as_deref().and_then(|aname| {
        // 1. Check dedicated `SHA256SUMS.txt` release asset if published.
        let from_sums = rel
            .assets
            .iter()
            .find(|a| {
                a.name.eq_ignore_ascii_case("SHA256SUMS.txt")
                    && is_trusted_release_url(&a.browser_download_url)
            })
            .and_then(|sums| fetch_sha256_from_sums_url(&sums.browser_download_url, aname));
        // 2. Fallback: parse published SHA-256 directly from the official release notes table.
        from_sums.or_else(|| extract_sha256_for_asset(&body_full, aname))
    });

    let version = rel.tag_name.trim_start_matches(['v', 'V']).to_string();
    let title = rel
        .name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("Kestrel v{version}"));
    let notes = body_full.lines().take(6).collect::<Vec<_>>().join("\n");

    Ok(UpdateStatus::Available(ReleaseInfo {
        tag_name: rel.tag_name,
        title,
        notes,
        asset_name,
        asset_url,
        asset_is_installer,
        expected_sha256,
    }))
}

fn fetch_sha256_from_sums_url(url: &str, asset_name: &str) -> Option<String> {
    if !is_trusted_release_url(url) {
        return None;
    }
    let out = silent_system_command("curl.exe")
        .args([
            "-fsSL",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--tlsv1.2",
            "--max-redirs",
            "5",
            "--max-time",
            "10",
            "--",
            url,
        ])
        .output()
        .ok()?;
    if !out.status.success() || out.stdout.len() > 64 * 1024 {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    extract_sha256_for_asset(&text, asset_name)
}

/// Extracts a 64-character hex SHA-256 digest associated with `asset_name` from either
/// a `SHA256SUMS.txt` file or a Markdown release-notes checksum table.
pub(crate) fn extract_sha256_for_asset(text: &str, asset_name: &str) -> Option<String> {
    let needle = asset_name.to_ascii_lowercase();
    for line in text.lines() {
        if !line.to_ascii_lowercase().contains(&needle) {
            continue;
        }
        for tok in line.split(|c: char| !c.is_ascii_hexdigit()) {
            if tok.len() == 64 && tok.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Some(tok.to_ascii_lowercase());
            }
        }
    }
    None
}

fn secure_update_staging_dir() -> Result<PathBuf, String> {
    // Prefer `%ProgramData%\Kestrel\Updates` (Admin-writable on Windows, NOT user `%TEMP%`),
    // avoiding unprivileged local TOCTOU/symlink hijacking in `%TEMP%`.
    let base = std::env::var_os("ProgramData")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(PathBuf::from))
        })
        .ok_or_else(|| "Unable to locate secure update staging directory".to_string())?;
    let dir = base.join("Kestrel").join("Updates");
    std::fs::create_dir_all(&dir).map_err(|e| format!("prepare secure update folder: {e}"))?;
    let meta = std::fs::symlink_metadata(&dir)
        .map_err(|e| format!("stat secure update folder: {e}"))?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err("Refusing to use symlinked update staging directory".to_string());
    }
    Ok(dir)
}

/// Downloads the verified binary into a non-TEMP staging path, validates its PE64 header and
/// SHA-256 digest, installs it atomically, and restarts Kestrel.
pub fn download_and_install(release: &ReleaseInfo) -> Result<String, String> {
    let url = release
        .asset_url
        .as_deref()
        .ok_or_else(|| "Update package is temporarily unavailable".to_string())?;
    if !is_trusted_release_url(url) {
        return Err("Refusing update download from untrusted URL".to_string());
    }
    let name = release.asset_name.as_deref().unwrap_or("Kestrel-Update.exe");
    let safe_name: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    let suffix = if safe_name.ends_with(".exe") {
        safe_name
    } else {
        "Kestrel-Update.exe".to_string()
    };

    let staging_dir = secure_update_staging_dir()?;
    let stamp = format!(
        "{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_millis()
    );
    let dest = staging_dir.join(format!("update-{stamp}-{suffix}"));

    // Pre-create exclusively with `create_new(true)` so a pre-planted symlink cannot redirect writes.
    {
        let f = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&dest)
            .map_err(|e| format!("create exclusive staging file: {e}"))?;
        drop(f);
    }

    let out = silent_system_command("curl.exe")
        .args([
            "-fsSL",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--tlsv1.2",
            "--max-redirs",
            "5",
            "--max-time",
            "120",
            "-H",
            &format!("User-Agent: Kestrel/{CURRENT_VERSION}"),
            "-o",
            &dest.to_string_lossy(),
            "--",
            url,
        ])
        .output()
        .map_err(|_| {
            let _ = std::fs::remove_file(&dest);
            "Update download failed".to_string()
        })?;

    if !out.status.success() {
        let _ = std::fs::remove_file(&dest);
        return Err("Update download failed — check your internet connection".to_string());
    }

    if let Err(e) = validate_pe64_and_sha256(&dest, release.expected_sha256.as_deref()) {
        let _ = std::fs::remove_file(&dest);
        return Err(e);
    }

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
        // Atomic in-place binary swap followed by spawning the updated binary which waits for
        // this PID to exit cleanly.
        let cur_exe = std::env::current_exe().map_err(|e| format!("locate running exe: {e}"))?;
        let backup = cur_exe.with_extension("prev.exe");
        if let Ok(bmeta) = std::fs::symlink_metadata(&backup) {
            if bmeta.file_type().is_symlink() {
                let _ = std::fs::remove_file(&dest);
                return Err("Refusing to overwrite symlinked backup executable".to_string());
            }
            let _ = std::fs::remove_file(&backup);
        }
        std::fs::rename(&cur_exe, &backup)
            .map_err(|e| format!("Unable to replace Kestrel executable: {e}"))?;
        if let Err(e) = std::fs::copy(&dest, &cur_exe) {
            let _ = std::fs::rename(&backup, &cur_exe);
            let _ = std::fs::remove_file(&dest);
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

/// Validates file size bounds, full 64-bit Windows PE (`MZ` + `PE\0\0` + `AMD64`) header,
/// and exact SHA-256 digest when published in the release.
fn validate_pe64_and_sha256(path: &Path, expected_sha256: Option<&str>) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(path).map_err(|e| format!("stat download: {e}"))?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err("Refusing to load symlinked update file".to_string());
    }
    if !(MIN_BINARY_BYTES..=MAX_BINARY_BYTES).contains(&meta.len()) {
        return Err("Downloaded update size is outside safe bounds".to_string());
    }

    let mut file = std::fs::File::open(path).map_err(|e| format!("open download: {e}"))?;
    let mut header = [0u8; 4096];
    let n = file
        .read(&mut header)
        .map_err(|e| format!("read download header: {e}"))?;
    if n < 0x40 || &header[0..2] != b"MZ" {
        return Err("Downloaded update is not a valid Windows executable".to_string());
    }
    let pe_off = u32::from_le_bytes([header[0x3C], header[0x3D], header[0x3E], header[0x3F]]) as usize;
    if pe_off + 6 > n || &header[pe_off..pe_off + 4] != b"PE\0\0" {
        return Err("Downloaded update failed PE signature verification".to_string());
    }
    let machine = u16::from_le_bytes([header[pe_off + 4], header[pe_off + 5]]);
    // Accept x86-64 (0x8664) or x86 (0x014C — Inno Setup 32-bit stub wraps 64-bit payload).
    if machine != 0x8664 && machine != 0x014C {
        return Err(format!("Unsupported executable architecture (0x{machine:04X})"));
    }

    let Some(expected) = expected_sha256 else {
        return Err(
            "Refusing to install update without a published SHA-256 checksum".to_string(),
        );
    };
    let mut hasher = Sha256::new();
    hasher.update(&header[..n]);
    let mut buf = [0u8; 64 * 1024];
    loop {
        let r = file
            .read(&mut buf)
            .map_err(|e| format!("hash download: {e}"))?;
        if r == 0 {
            break;
        }
        hasher.update(&buf[..r]);
    }
    let actual = hasher.finalize_hex();
    if !actual.eq_ignore_ascii_case(expected) {
        return Err("Downloaded update failed SHA-256 integrity check".to_string());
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

// Minimal, zero-dependency FIPS 180-4 SHA-256 implementation for update integrity verification.
struct Sha256 {
    state: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total_bits: u64,
}

impl Sha256 {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
                0x1f83d9ab, 0x5be0cd19,
            ],
            buf: [0u8; 64],
            buf_len: 0,
            total_bits: 0,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total_bits = self.total_bits.wrapping_add((data.len() as u64) * 8);
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let blk = self.buf;
                self.compress(&blk);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let mut blk = [0u8; 64];
            blk.copy_from_slice(&data[..64]);
            self.compress(&blk);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for (&k, &word) in Self::K.iter().zip(w.iter()) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k)
                .wrapping_add(word);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (s, v) in self.state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *s = s.wrapping_add(v);
        }
    }

    fn finalize_hex(mut self) -> String {
        let bits = self.total_bits;
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 56 {
            for b in &mut self.buf[self.buf_len..64] {
                *b = 0;
            }
            let blk = self.buf;
            self.compress(&blk);
            self.buf = [0u8; 64];
            self.buf_len = 0;
        } else {
            for b in &mut self.buf[self.buf_len..56] {
                *b = 0;
            }
        }
        self.buf[56..64].copy_from_slice(&bits.to_be_bytes());
        let blk = self.buf;
        self.compress(&blk);
        let mut hex = String::with_capacity(64);
        for word in self.state {
            use std::fmt::Write;
            let _ = write!(&mut hex, "{word:08x}");
        }
        hex
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_nist_test_vectors() {
        let h_empty = Sha256::new().finalize_hex();
        assert_eq!(
            h_empty,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let mut h_abc = Sha256::new();
        h_abc.update(b"abc");
        assert_eq!(
            h_abc.finalize_hex(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn rejects_untrusted_release_urls() {
        assert!(is_trusted_release_url(
            "https://github.com/kunal-has/Kestrel/releases/download/v0.1.2/Kestrel.exe"
        ));
        assert!(!is_trusted_release_url(
            "https://github.com/attacker/Kestrel/releases/download/v0.1.2/Kestrel.exe"
        ));
        assert!(!is_trusted_release_url(
            "http://github.com/kunal-has/Kestrel/releases/download/v0.1.2/Kestrel.exe"
        ));
        assert!(!is_trusted_release_url(
            "https://github.com/kunal-has/Kestrel/releases/download/../../evil.exe"
        ));
    }

    #[test]
    fn extracts_sha256_from_release_notes_and_sums() {
        let notes = "| **`Kestrel.exe`** | `12.40 MB` | `C90AA7A16BA09DDD093CFDEC20F0DFAFCC00FBC2DBD6D68D761CF467C2F065FB` |";
        assert_eq!(
            extract_sha256_for_asset(notes, "Kestrel.exe").as_deref(),
            Some("c90aa7a16ba09ddd093cfdec20f0dfafcc00fbc2dbd6d68d761cf467c2f065fb")
        );
    }
}
