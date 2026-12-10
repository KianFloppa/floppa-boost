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
    ];
    for (keys, keep, text) in list {
        if keys.iter().any(|x| k.contains(x)) {
            return Some((*keep, text));
        }
    }
    None
}

// ---------------- background services of installed programs ----------------

/// An auto-start service that belongs to an installed program (not to Windows, a driver, AMD,
/// security software or an anti-cheat).
#[derive(Clone)]
pub struct BgService {
    pub name: String,
    pub display: String,
    pub company: String,
    pub path: String,
    /// starts with Windows right now
    pub auto: bool,
    pub delayed: bool,
    pub running: bool,
}

/// Never listed, so they can never be switched off here. Matched anywhere in name, title, maker or path.
const SERVICE_SKIP: &[&str] = &[
    // the user's rule: nothing from AMD is touched
    "advanced micro devices", "radeon", "ryzen", "ati technologies",
    // other graphics, chipset and audio drivers
    "nvidia", "intel corporation", "intel(r)", "realtek",
    // anti-cheat
    "easyanticheat", "battleye", "beservice", "vanguard", "faceit", "elytra", "punkbuster",
    // security software
    "defender", "antivirus", "anti-virus", "kaspersky", "bitdefender", "avast", "norton", "mcafee", "malwarebytes", "sophos", "trend micro", "f-secure", "g data", "avira", "crowdstrike", "sentinelone",
    // Microsoft and the game platforms' own install services
    "microsoft", "steam client service",
];
/// Same, but matched as whole words only (so "amd64" in a path or "research" in a name don't count).
const SERVICE_SKIP_WORDS: &[&str] = &["amd", "ati", "intel", "vgc", "eset", "esea", "avg"];

fn service_skipped(hay: &str) -> bool {
    SERVICE_SKIP.iter().any(|k| hay.contains(k))
        || hay.split(|c: char| !c.is_alphanumeric()).any(|w| SERVICE_SKIP_WORDS.contains(&w) || (w.starts_with("amd") && !w.starts_with("amd64")))
}

/// Lists program services that start with Windows, plus those in `off_by_us` (switched off here earlier).
pub fn services(off_by_us: &[String]) -> Vec<BgService> {
    // no double quotes in the script: [char]34 stands for the quote character
    let script = "$ErrorActionPreference = 'SilentlyContinue'; $q = [char]34; $win = $env:SystemRoot + '\\*'; Get-CimInstance Win32_Service | ForEach-Object { $p = [string]$_.PathName; $exe = ''; if ($p -match ('^\\s*' + $q + '([^' + $q + ']+)' + $q)) { $exe = $Matches[1] } elseif ($p -match '^\\s*(.+?\\.exe)') { $exe = $Matches[1] }; if ($exe -and (($exe -notlike $win) -or ($exe -match 'nahimic'))) { $c = ''; try { $c = [string](Get-Item -LiteralPath $exe -ErrorAction Stop).VersionInfo.CompanyName } catch {}; ($_.Name, $_.DisplayName, $c, $exe, $_.StartMode, $_.State, [int][bool]$_.DelayedAutoStart) -join '|' } }";
    let out = match crate::run::ps(script, 40) {
        Ok(o) => o.stdout,
        Err(_) => return Vec::new(),
    };
    let mut v: Vec<BgService> = out
        .lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.trim().split('|').collect();
            if p.len() != 7 || p[0].is_empty() {
                return None;
            }
            let s = BgService {
                name: p[0].to_string(),
                display: p[1].to_string(),
                company: p[2].trim().to_string(),
                path: p[3].to_string(),
                auto: p[4].eq_ignore_ascii_case("Auto"),
                delayed: p[6] == "1",
                running: p[5].eq_ignore_ascii_case("Running"),
            };
            let hay = format!("{} {} {} {}", s.name, s.display, s.company, s.path).to_lowercase();
            if service_skipped(&hay) {
                return None;
            }
            (s.auto || off_by_us.iter().any(|n| n.eq_ignore_ascii_case(&s.name))).then_some(s)
        })
        .collect();
    v.sort_by(|a, b| a.display.to_lowercase().cmp(&b.display.to_lowercase()));
    v
}

/// `mode`: "auto", "delayed-auto" or "demand" (Manual: the program can still start it when it needs it)
pub fn set_service_start(name: &str, mode: &str) -> Result<(), String> {
    if !matches!(mode, "auto" | "delayed-auto" | "demand") {
        return Err("unknown start mode".into());
    }
    let o = crate::run::run("sc.exe", &["config", name, "start=", mode], 20)?;
    if o.ok {
        Ok(())
    } else {
        Err(format!("Windows refused to change the service \"{name}\""))
    }
}

/// What a known service is: (keep_on, text)
pub fn service_about(s: &BgService) -> Option<(bool, &'static str)> {
    let k = format!("{} {} {} {}", s.name, s.display, s.company, s.path).to_lowercase();
    let list: &[(&[&str], bool, &str)] = &[
        (&["nahimic"], false, "Nahimic audio effects: widely reported to cause stutter and crashes in games. Safe to switch off if you don't use its sound effects"),
        (&["armoury", "armourycrate", "rog live", "asus com service", "asuscertservice", "lightingservice"], false, "ASUS Armoury Crate / lighting: only needed while you change RGB or fan profiles"),
        (&["msi center", "msi_central", "dragon center", "mystic"], false, "MSI Center / Mystic Light: only needed while you change RGB or fan profiles"),
        (&["gigabyte", "aorus", "rgb fusion", "easytune"], false, "Gigabyte control software: only needed while you change RGB or fan profiles"),
        (&["icue", "corsair"], false, "Corsair iCUE: needed for RGB effects and macros that are not saved on the device itself"),
        (&["razer"], false, "Razer software: needed for profiles and macros that are not saved on the device itself"),
        (&["lghub", "logi"], false, "Logitech software: needed for profiles that are not saved on the device itself"),
        (&["steelseries"], false, "SteelSeries software: needed for profiles that are not saved on the device itself"),
        (&["killer"], false, "Killer network prioritisation: the network card works without it"),
        (&["wallpaper"], false, "Animated wallpaper service: uses the graphics card in the background"),
        (&["adobe"], false, "Adobe background service (updates, licensing): the Adobe apps start it when they need it"),
        (&["vpn", "wireguard", "openvpn", "tailscale", "zerotier"], true, "VPN: keep on if your VPN should connect by itself"),
        (&["vmware", "virtualbox", "vbox", "docker", "wsl"], false, "Virtual machine service: only needed while you use virtual machines"),
        (&["print", "scan", "epson", "canon", "brother", "hp "], false, "Printer / scanner service: only needed while you print or scan"),
        (&["update", "updater"], false, "Updater: checks for updates in the background"),
    ];
    for (keys, keep, text) in list {
        if keys.iter().any(|x| k.contains(x)) {
            return Some((*keep, text));
        }
    }
    None
}
