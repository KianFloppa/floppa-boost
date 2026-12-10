//! Startup apps: the same on/off switch Task Manager's "Startup apps" tab uses
//! (Explorer\StartupApproved). Nothing is deleted, every app can be switched back on.

use crate::reg::{self, Root, Val};

pub struct StartupApp {
    pub name: String,
    pub command: String,
    pub source: &'static str,
    pub enabled: bool,
    approved_root: Root,
    approved_path: &'static str,
}

const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";

fn enabled_flag(root: Root, path: &str, name: &str) -> bool {
    match reg::read(root, path, name) {
        // first byte: 2 / 6 = on, 3 / 7 = off (Task Manager convention)
        Val::Bin(b) if !b.is_empty() => b[0] & 1 == 0,
        _ => true,
    }
}

pub fn list() -> Vec<StartupApp> {
    let mut out = Vec::new();
    let sources: [(Root, &str, &str, &str); 3] = [
        (Root::HKCU, r"Software\Microsoft\Windows\CurrentVersion\Run", r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run", "Current user"),
        (Root::HKLM, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run", r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run", "All users"),
        (Root::HKLM, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32", "All users (32-bit)"),
    ];
    for (root, run, approved, label) in sources {
        for (name, v) in reg::values(root, run) {
            let command = match v {
                Val::Str(s) => s,
                _ => String::new(),
            };
            out.push(StartupApp {
                enabled: enabled_flag(root, approved, &name),
                name,
                command,
                source: label,
                approved_root: root,
                approved_path: approved,
            });
        }
    }
    // shortcuts in the user's Startup folder
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let dir = std::path::PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs\Startup");
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.eq_ignore_ascii_case("desktop.ini") {
                    continue;
                }
                let approved = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder";
                out.push(StartupApp {
                    enabled: enabled_flag(Root::HKCU, approved, &n),
                    command: e.path().to_string_lossy().into_owned(),
                    name: n,
                    source: "Startup folder",
                    approved_root: Root::HKCU,
                    approved_path: approved,
                });
            }
        }
    }
    let _ = APPROVED;
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

pub fn set_enabled(app: &mut StartupApp, on: bool) -> Result<(), String> {
    let mut data = vec![0u8; 12];
    data[0] = if on { 2 } else { 3 };
    if !on {
        // bytes 4..12: when it was disabled (FILETIME), like Task Manager writes it
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() / 100).unwrap_or(0) as u64 + 116_444_736_000_000_000;
        data[4..12].copy_from_slice(&now.to_le_bytes());
    }
    reg::write(app.approved_root, app.approved_path, &app.name, &Val::Bin(data))?;
    app.enabled = on;
    Ok(())
}

/// What a known startup app is, and whether it's safe to switch off: (keep_on, text)
pub fn about(app: &StartupApp) -> Option<(bool, &'static str)> {
    let k = format!("{} {}", app.name, app.command).to_lowercase();
    let list: &[(&[&str], bool, &str)] = &[
        (&["csp-verifier", "cspverifier"], false, "CSGOPREMIER.com anti-cheat (CS:GO community platform, signed). Only needed while you play there"),
        (&["securityhealth"], true, "Windows Security icon: keep on"),
        (&["rtkaud", "realtek"], true, "Realtek audio: keep on"),
        (&["nvidia", "nvbackend", "nvcpl"], true, "NVIDIA driver tools: keep on"),
        (&["radeon", "amd software", "amdrsserv"], true, "AMD driver tools: keep on"),
        (&["lghub", "g hub", "razer", "synapse", "steelseries", "icue", "corsair", "wooting", "glorious"], true, "Mouse / keyboard software: keep on if you use its DPI or profiles"),
        (&["discord"], false, "Discord: safe to switch off, open it when you need it"),
        (&["steam"], false, "Steam: safe to switch off, it opens when you start a game"),
        (&["epicgameslauncher", "epic games"], false, "Epic Games Launcher: safe to switch off"),
        (&["spotify"], false, "Spotify: safe to switch off"),
        (&["onedrive"], false, "OneDrive: syncs files in the background. Switch off if you don't use it"),
        (&["msedge", "edge"], false, "Microsoft Edge pre-loading: safe to switch off"),
        (&["teams"], false, "Microsoft Teams: safe to switch off"),
        (&["obs"], false, "OBS: safe to switch off, open it when you record"),
        (&["floppacrosshair"], false, "Floppa Crosshair: don't run it during THE FINALS"),
    ];
    for (keys, keep, text) in list {
        if keys.iter().any(|x| k.contains(x)) {
            return Some((*keep, text));
        }
    }
    None
}
