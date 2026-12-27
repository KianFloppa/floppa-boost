//! Self-update from floppaboost.pages.dev (Cloudflare Pages, served from the repo's updates/ folder).
//! version.json: { "version": "0.7.0", "sha256": "<hex>", "file": "FloppaBoost.exe", "notes": "..." }
//! The download is checked against the SHA-256 before it replaces anything, so a broken or
//! cut-off download is never installed. The running exe is renamed (Windows allows that),
//! the new one is put in its place and started, and the old copy is deleted on the next start.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::PathBuf;

pub const BASE: &str = "https://floppaboost.pages.dev";

#[derive(Deserialize, Clone)]
pub struct Info {
    pub version: String,
    pub sha256: String,
    pub file: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub notes: String,
}

#[derive(Clone)]
pub enum State {
    Checking,
    UpToDate,
    Downloading(String),
    Ready(String),
    Failed(String),
    /// a newer version was found by "Check for updates"; it is installed only when the user says so
    Available(String),
    /// no automatic checks (switched off, or not allowed yet); only "Check for updates" checks
    Manual,
}

fn parse(v: &str) -> Vec<u32> {
    v.trim().trim_start_matches('v').split('.').map(|x| x.parse().unwrap_or(0)).collect()
}

pub fn newer(remote: &str, local: &str) -> bool {
    parse(remote) > parse(local)
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(60)))
        .user_agent(format!("FloppaBoost/{}", crate::VERSION))
        .build()
        .into()
}

pub fn check() -> Result<Option<Info>, String> {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let text = agent()
        .get(&format!("{BASE}/version.json?t={t}"))
        .call()
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    let info: Info = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    Ok(if newer(&info.version, crate::VERSION) { Some(info) } else { None })
}

fn exe_path() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| e.to_string())
}

fn old_path(exe: &std::path::Path) -> PathBuf {
    exe.with_extension("old.exe")
}

/// Downloads, verifies and swaps in the new exe. Afterwards call `restart()`.
pub fn download_and_swap(info: &Info) -> Result<(), String> {
    // only files next to version.json on our own site
    if info.file.contains('/') || info.file.contains('\\') || info.file.contains("..") {
        return Err("bad file name in version.json".into());
    }
    let resp = agent().get(&format!("{BASE}/{}", info.file)).call().map_err(|e| e.to_string())?;
    let mut data = Vec::with_capacity(8 << 20);
    resp.into_body().into_reader().take(64 << 20).read_to_end(&mut data).map_err(|e| e.to_string())?;
    let hash = Sha256::digest(&data);
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    if !hex.eq_ignore_ascii_case(info.sha256.trim()) {
        return Err("download check failed (hash mismatch), nothing was changed".into());
    }
    if data.len() < 1 << 20 || &data[..2] != b"MZ" {
        return Err("download is not a valid exe, nothing was changed".into());
    }
    let exe = exe_path()?;
    let tmp = exe.with_extension("new.exe");
    std::fs::write(&tmp, &data).map_err(|e| format!("could not save the update: {e}"))?;
    let old = old_path(&exe);
    let _ = std::fs::remove_file(&old);
    if let Err(e) = std::fs::rename(&exe, &old) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("could not replace the exe: {e}"));
    }
    if let Err(e) = std::fs::rename(&tmp, &exe) {
        // put the old one back
        let _ = std::fs::rename(&old, &exe);
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("could not replace the exe: {e}"));
    }
    Ok(())
}

/// Starts the new exe and ends this one.
pub fn restart() -> ! {
    if let Ok(exe) = exe_path() {
        let _ = std::process::Command::new(exe).arg("--after-update").spawn();
    }
    std::process::exit(0);
}

/// Removes the previous version left over from the last update (and a half-finished download).
pub fn cleanup_old() {
    if let Ok(exe) = exe_path() {
        let _ = std::fs::remove_file(exe.with_extension("new.exe"));
        let old = old_path(&exe);
        for _ in 0..20 {
            if !old.exists() || std::fs::remove_file(&old).is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    }
}
