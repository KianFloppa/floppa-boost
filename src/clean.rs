//! Clean up: only junk Windows itself would also throw away. Never shader caches (deleting them
//! causes stutter while games rebuild them), never the Recycle Bin, Downloads, Windows.old or Prefetch.
//! Files in use are skipped, links/junctions are never followed, and age filters keep anything that
//! a running installer or app might still need.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

#[derive(Clone)]
pub enum How {
    /// delete files in these folders that are at least `min_age_days` old (and only names matching `only`, if set)
    /// `files`: single files deleted on their own (never a whole folder)
    Files { dirs: Vec<PathBuf>, files: Vec<PathBuf>, min_age_days: u64, only: Option<&'static [&'static str]>, recursive: bool },
    /// Microsoft's own component store cleanup (superseded Windows Update files)
    Dism,
    /// Microsoft's own cmdlet for the Delivery Optimization cache
    DeliveryOpt,
    /// every restore point (shadow copy) of the Windows drive except the newest one
    RestorePoints,
}

#[derive(Clone)]
pub struct Cat {
    #[allow(dead_code)]
    pub id: &'static str,
    pub name: &'static str,
    /// one line under the name
    pub short: &'static str,
    /// full explanation (hover)
    pub desc: &'static str,
    pub default_on: bool,
    pub how: How,
    /// Some(reason) = skip it right now (checked when measuring and again right before cleaning)
    pub guard: fn() -> Option<&'static str>,
}

fn no_guard() -> Option<&'static str> {
    None
}

fn guard_finals() -> Option<&'static str> {
    if crate::checks::finals_running() { Some("skipped: THE FINALS is running, close it first") } else { None }
}

/// Windows setup leftovers: not while an update waits for a restart, and not while Windows can still
/// go back to the previous version (the files can be part of that)
fn guard_setup() -> Option<&'static str> {
    use crate::reg::{key_exists, Root};
    if key_exists(Root::HKLM, r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired")
        || key_exists(Root::HKLM, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending")
    {
        return Some("skipped: an update waits for a restart, restart first");
    }
    let sys = env("SystemDrive");
    let sys = if sys.as_os_str().is_empty() { PathBuf::from("C:") } else { sys };
    if PathBuf::from(format!("{}\\Windows.old", sys.display())).exists() {
        return Some("skipped: Windows can still go back to the previous version (Windows.old exists)");
    }
    None
}

fn env(v: &str) -> PathBuf {
    std::env::var_os(v).map(PathBuf::from).unwrap_or_default()
}

pub fn categories() -> Vec<Cat> {
    let win = env("SystemRoot");
    let win = if win.as_os_str().is_empty() { PathBuf::from(r"C:\Windows") } else { win };
    let sys = env("SystemDrive");
    let sys = if sys.as_os_str().is_empty() { PathBuf::from("C:") } else { sys };
    let local = env("LOCALAPPDATA");
    let pdata = env("ProgramData");
    vec![
        Cat {
            id: "user_temp",
            name: "Your temporary files",
            short: "Installer and app leftovers in your Temp folder, older than 1 day",
            desc: "Leftovers from installers and apps in your Temp folder. Only files older than 1 day, files in use are skipped.",
            default_on: true,
            how: How::Files { dirs: vec![std::env::temp_dir()], files: vec![], min_age_days: 1, only: None, recursive: true },
            guard: no_guard,
        },
        Cat {
            id: "win_temp",
            name: "Windows temporary files",
            short: "The Windows Temp folder, older than 1 day",
            desc: "The Windows Temp folder. Only files older than 1 day, files in use are skipped.",
            default_on: true,
            how: How::Files { dirs: vec![win.join("Temp")], files: vec![], min_age_days: 1, only: None, recursive: true },
            guard: no_guard,
        },
        Cat {
            id: "win_update",
            name: "Old Windows Update files",
            short: "Updates that newer ones replaced (Microsoft's DISM cleanup, 5-30 min)",
            desc: "Removes update files that newer updates have replaced, with Microsoft's own tool (DISM component cleanup, same as Disk Cleanup's \"Windows Update Cleanup\"). Runs last and can take 5-30 minutes, progress is shown. Recent updates stay uninstallable. Closing Floppa Boost meanwhile is safe: Windows finishes it in the background.",
            default_on: true,
            how: How::Dism,
            guard: no_guard,
        },
        Cat {
            id: "setup_leftovers",
            name: "Windows setup leftovers",
            short: "Files left after feature and Insider updates ($WINDOWS.~BT / ~WS), older than 10 days",
            desc: "Windows Setup leaves its working folders ($WINDOWS.~BT and $WINDOWS.~WS on the Windows drive) after feature updates and Insider builds, often several GB. Only files older than 10 days. Skipped while an update waits for a restart, and while Windows can still go back to the previous version (Windows.old exists), so going back keeps working. Files Windows protects are left alone.",
            default_on: true,
            how: How::Files { dirs: vec![PathBuf::from(format!("{}\\$WINDOWS.~BT", sys.display())), PathBuf::from(format!("{}\\$WINDOWS.~WS", sys.display()))], files: vec![], min_age_days: 10, only: None, recursive: true },
            guard: guard_setup,
        },
        Cat {
            id: "delivery_opt",
            name: "Delivery Optimization cache",
            short: "Update pieces Windows keeps to share (Microsoft's own command)",
            desc: "Downloaded update pieces Windows keeps to share. Cleared with Microsoft's own command, Windows re-downloads anything it still needs.",
            default_on: true,
            how: How::DeliveryOpt,
            guard: no_guard,
        },
        Cat {
            id: "wer",
            name: "Error reports",
            short: "Old Windows Error Reporting files",
            desc: "Old Windows Error Reporting files (already sent or never needed).",
            default_on: true,
            how: How::Files {
                dirs: vec![
                    pdata.join(r"Microsoft\Windows\WER\ReportArchive"),
                    pdata.join(r"Microsoft\Windows\WER\ReportQueue"),
                    pdata.join(r"Microsoft\Windows\WER\Temp"),
                    local.join(r"Microsoft\Windows\WER\ReportArchive"),
                    local.join(r"Microsoft\Windows\WER\ReportQueue"),
                ],
                files: vec![],
                min_age_days: 0,
                only: None,
                recursive: true,
            },
            guard: no_guard,
        },
        Cat {
            id: "gpu_reports",
            name: "Graphics driver crash reports",
            short: "Reports Windows writes when the graphics driver hangs, older than 3 days",
            desc: "When the graphics driver stops responding (a black screen or \"display driver stopped responding\"), Windows writes a report to LiveKernelReports. These can be hundreds of MB to several GB each. Only reports older than 3 days, so a recent one stays if you want to look into it. Your graphics driver itself is not touched.",
            default_on: true,
            how: How::Files { dirs: vec![win.join("LiveKernelReports")], files: vec![], min_age_days: 3, only: None, recursive: true },
            guard: no_guard,
        },
        Cat {
            id: "finals_crashes",
            name: "THE FINALS crash files and old logs",
            short: "The game's crash reports and log files older than 2 days (not its settings)",
            desc: "THE FINALS keeps a crash report folder for every crash (about 8-19 MB each, with a memory dump), a small crash reporter folder, and a log file for every start (in %LOCALAPPDATA%\\Discovery\\Saved). This deletes the ones older than 2 days, so the newest crash stays if you want to report it. Never touched: the game's settings file, your key bindings and options (SaveGames), the shader pipeline caches (deleting them causes stutter) and the downloaded menu pictures. Only while the game is closed.",
            default_on: true,
            how: How::Files {
                // Config\CrashReportClient: one small folder per crash report the game's crash reporter showed
                dirs: vec![local.join(r"Discovery\Saved\Crashes"), local.join(r"Discovery\Saved\Logs"), local.join(r"Discovery\Saved\Config\CrashReportClient")],
                files: vec![],
                min_age_days: 2,
                only: Some(&[".log", ".dmp", ".xml", ".txt", ".runtime-xml", ".json", ".ini"]),
                recursive: true,
            },
            guard: guard_finals,
        },
        Cat {
            id: "logs",
            name: "Old Windows log files",
            short: "Component servicing logs (CBS) older than 7 days",
            desc: "Component servicing logs (CBS) older than 7 days. The current log is kept.",
            default_on: true,
            how: How::Files { dirs: vec![win.join(r"Logs\CBS")], files: vec![], min_age_days: 7, only: Some(&[".log", ".cab"]), recursive: false },
            guard: no_guard,
        },
        Cat {
            id: "thumbs",
            name: "Thumbnail cache",
            short: "Picture and video previews in Explorer (rebuilt when needed)",
            desc: "Picture and video previews in Explorer. Windows rebuilds them when you open a folder. Files Explorer is using are skipped.",
            default_on: true,
            how: How::Files { dirs: vec![local.join(r"Microsoft\Windows\Explorer")], files: vec![], min_age_days: 0, only: Some(&["thumbcache_"]), recursive: false },
            guard: no_guard,
        },
        Cat {
            id: "dumps",
            name: "Crash dumps",
            short: "Memory dumps from app crashes and bluescreens",
            desc: "Memory dumps from crashes and bluescreens (Minidump, CrashDumps and MEMORY.DMP). Keep them if you are still trying to find the cause of a crash.",
            default_on: false,
            how: How::Files {
                dirs: vec![win.join("Minidump"), local.join("CrashDumps")],
                files: vec![win.join("MEMORY.DMP")],
                min_age_days: 0,
                only: None,
                recursive: true,
            },
            guard: no_guard,
        },
        Cat {
            id: "restore_points",
            name: "Older restore points",
            short: "All restore points of the Windows drive except the newest one",
            desc: "Deletes every restore point (shadow copy) of the Windows drive except the newest one, like Disk Cleanup's \"System Restore and Shadow Copies\". The newest stays as your safety net. Older restore points can't be used afterwards.",
            default_on: false,
            how: How::RestorePoints,
            guard: no_guard,
        },
    ]
}

fn old_enough(meta: &std::fs::Metadata, min_age_days: u64) -> bool {
    if min_age_days == 0 {
        return true;
    }
    let limit = Duration::from_secs(min_age_days * 86_400);
    let t = meta.modified().ok().or_else(|| meta.created().ok());
    match t.and_then(|t| SystemTime::now().duration_since(t).ok()) {
        Some(age) => age >= limit,
        None => false,
    }
}

fn matches(name: &str, only: Option<&[&str]>) -> bool {
    match only {
        None => true,
        Some(list) => {
            let n = name.to_lowercase();
            list.iter().any(|p| if p.starts_with('.') { n.ends_with(p) } else { n.starts_with(p) })
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Walk {
    bytes: u64,
    files: u64,
    /// in use or protected (only when deleting)
    skipped: u64,
    /// matching files kept because they are newer than the age limit
    newer: u64,
}

impl std::ops::AddAssign for Walk {
    fn add_assign(&mut self, o: Walk) {
        self.bytes += o.bytes;
        self.files += o.files;
        self.skipped += o.skipped;
        self.newer += o.newer;
    }
}

/// One file: counted or deleted if it matches and is old enough.
fn one(p: &Path, meta: &std::fs::Metadata, min_age_days: u64, only: Option<&[&str]>, delete: bool) -> Walk {
    let mut w = Walk::default();
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !matches(&name, only) {
        return w;
    }
    if !old_enough(meta, min_age_days) {
        w.newer = 1;
        return w;
    }
    if delete && std::fs::remove_file(p).is_err() {
        w.skipped = 1; // in use or protected: left alone
    } else {
        w.bytes = meta.len();
        w.files = 1;
    }
    w
}

/// Walks a folder. `delete` = actually delete.
fn walk(dir: &Path, min_age_days: u64, only: Option<&[&str]>, recursive: bool, delete: bool, depth: u32) -> Walk {
    let mut w = Walk::default();
    if depth > 32 {
        return w;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return w };
    for e in rd.flatten() {
        let p = e.path();
        // symlink_metadata: never follow links or junctions out of the folder
        let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
        let ft = meta.file_type();
        if ft.is_symlink() || is_reparse(&meta) {
            continue;
        }
        if ft.is_dir() {
            if recursive {
                w += walk(&p, min_age_days, only, recursive, delete, depth + 1);
                if delete {
                    // removes the folder only if it is empty now
                    let _ = std::fs::remove_dir(&p);
                }
            }
            continue;
        }
        w += one(&p, &meta, min_age_days, only, delete);
    }
    w
}

/// folders plus single files of a Files category
fn walk_all(dirs: &[PathBuf], files: &[PathBuf], min_age_days: u64, only: Option<&[&str]>, recursive: bool, delete: bool) -> Walk {
    let mut w = Walk::default();
    for d in dirs {
        w += walk(d, min_age_days, only, recursive, delete, 0);
    }
    for f in files {
        if let Ok(meta) = std::fs::symlink_metadata(f) {
            if meta.is_file() && !is_reparse(&meta) {
                w += one(f, &meta, min_age_days, None, delete);
            }
        }
    }
    w
}

fn is_reparse(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
}

fn delivery_dir() -> PathBuf {
    let win = env("SystemRoot");
    let win = if win.as_os_str().is_empty() { PathBuf::from(r"C:\Windows") } else { win };
    win.join(r"ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache")
}

pub struct Scan {
    /// None = size only known after cleaning (DISM, restore points)
    pub bytes: Option<u64>,
    pub files: u64,
    /// matching files kept because they are too new
    pub newer: u64,
    /// why it is skipped right now, or extra information (restore points)
    pub note: Option<String>,
}

/// restore points of the Windows drive: (count, bytes used by all of them)
fn restore_points() -> Option<(u64, u64)> {
    let out = ps("$v = (Get-CimInstance Win32_Volume | Where-Object { $_.DriveLetter -eq $env:SystemDrive }).DeviceID; $n = @(Get-CimInstance Win32_ShadowCopy | Where-Object { $_.VolumeName -eq $v }).Count; $u = (Get-CimInstance Win32_ShadowStorage | Where-Object { $_.Volume.DeviceID -eq $v } | Measure-Object -Property UsedSpace -Sum).Sum; [string]$n + '|' + [string][uint64]$u").ok()?;
    let (n, u) = out.trim().split_once('|')?;
    Some((n.trim().parse().ok()?, u.trim().parse().unwrap_or(0)))
}

pub fn scan(c: &Cat) -> Scan {
    if let Some(why) = (c.guard)() {
        return Scan { bytes: Some(0), files: 0, newer: 0, note: Some(why.to_string()) };
    }
    match &c.how {
        How::Files { dirs, files, min_age_days, only, recursive } => {
            let w = walk_all(dirs, files, *min_age_days, *only, *recursive, false);
            Scan { bytes: Some(w.bytes), files: w.files, newer: w.newer, note: None }
        }
        How::DeliveryOpt => {
            let w = walk(&delivery_dir(), 0, None, true, false, 0);
            Scan { bytes: Some(w.bytes), files: w.files, newer: 0, note: None }
        }
        How::Dism => Scan { bytes: None, files: 0, newer: 0, note: Some("size measured by Windows while cleaning".into()) },
        How::RestorePoints => match restore_points() {
            Some((n, _)) if n <= 1 => Scan { bytes: Some(0), files: 0, newer: n, note: Some(if n == 1 { "only 1 restore point, it stays".into() } else { "no restore points".into() }) },
            Some((n, used)) => Scan { bytes: None, files: n - 1, newer: 1, note: Some(format!("{} older restore points, all restore points use {}", n - 1, fmt(used))) },
            None => Scan { bytes: None, files: 0, newer: 0, note: Some("Windows didn't list the restore points".into()) },
        },
    }
}

pub struct Result {
    pub freed: u64,
    pub skipped: u64,
    pub note: String,
}

fn ps(cmd: &str) -> std::result::Result<String, String> {
    let o = crate::run::ps(cmd, 300)?;
    if o.ok && o.stderr.is_empty() { Ok(o.stdout) } else { Err(o.stderr.lines().next().unwrap_or("failed").to_string()) }
}

fn sys_free() -> (char, f64) {
    let sys = env("SystemDrive");
    let drive = sys.to_string_lossy().chars().next().unwrap_or('C');
    (drive, crate::checks::disk_space(drive).map(|(f, _)| f).unwrap_or(0.0))
}

pub fn clean(c: &Cat, progress: &mut dyn FnMut(String)) -> Result {
    if let Some(why) = (c.guard)() {
        return Result { freed: 0, skipped: 0, note: why.to_string() };
    }
    match &c.how {
        How::Files { dirs, files, min_age_days, only, recursive } => {
            let w = walk_all(dirs, files, *min_age_days, *only, *recursive, true);
            Result { freed: w.bytes, skipped: w.skipped, note: String::new() }
        }
        How::DeliveryOpt => {
            let before = scan(c).bytes.unwrap_or(0);
            let r = ps("Delete-DeliveryOptimizationCache -Force");
            let after = scan(c).bytes.unwrap_or(0);
            Result { freed: before.saturating_sub(after), skipped: 0, note: r.err().unwrap_or_default() }
        }
        How::RestorePoints => {
            let (drive, before) = sys_free();
            progress("deleting older restore points...".into());
            let r = ps("$v = (Get-CimInstance Win32_Volume | Where-Object { $_.DriveLetter -eq $env:SystemDrive }).DeviceID; $s = @(Get-CimInstance Win32_ShadowCopy | Where-Object { $_.VolumeName -eq $v } | Sort-Object InstallDate); if ($s.Count -gt 1) { $s | Select-Object -First ($s.Count - 1) | Remove-CimInstance }; $s.Count");
            let after = crate::checks::disk_space(drive).map(|(f, _)| f).unwrap_or(0.0);
            let freed = ((after - before).max(0.0) * 1024f64.powi(3)) as u64;
            let note = match r {
                Ok(n) => match n.trim().parse::<u64>() {
                    Ok(n) if n > 1 => format!("{} older restore points deleted, the newest stays", n - 1),
                    _ => "nothing to delete, the only restore point stays".into(),
                },
                Err(e) => format!("Windows refused: {e}"),
            };
            Result { freed, skipped: 0, note }
        }
        How::Dism => {
            use std::io::Read as _;
            let sys = env("SystemDrive");
            let drive = sys.to_string_lossy().chars().next().unwrap_or('C');
            let before = crate::checks::disk_space(drive).map(|(f, _)| f).unwrap_or(0.0);
            let start = std::time::Instant::now();
            // no /Quiet: DISM prints "[====  42.0%  ]" which we show as live progress
            let child = std::process::Command::new("dism.exe")
                .args(["/Online", "/Cleanup-Image", "/StartComponentCleanup", "/NoRestart"])
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null())
                .creation_flags(0x0800_0000)
                .spawn();
            let note = match child {
                Ok(mut ch) => {
                    let mut buf = [0u8; 512];
                    let mut tail = String::new();
                    if let Some(mut out) = ch.stdout.take() {
                        while let Ok(n) = out.read(&mut buf) {
                            if n == 0 {
                                break;
                            }
                            tail.push_str(&String::from_utf8_lossy(&buf[..n]));
                            if tail.len() > 400 {
                                tail = keep_tail(&tail, 200);
                            }
                            let pct = last_percent(&tail);
                            let mins = start.elapsed().as_secs() / 60;
                            progress(match pct {
                                Some(p) => format!("{p:.0} % ({mins} min)"),
                                None => format!("starting ({mins} min)"),
                            });
                        }
                    }
                    match ch.wait() {
                        Ok(st) if st.success() => String::new(),
                        Ok(st) => format!(
                            "Windows skipped it (code {}). Usually an update is waiting for a restart: restart and try again.",
                            st.code().unwrap_or(-1)
                        ),
                        Err(e) => e.to_string(),
                    }
                }
                Err(e) => e.to_string(),
            };
            let after = crate::checks::disk_space(drive).map(|(f, _)| f).unwrap_or(0.0);
            let freed = ((after - before).max(0.0) * 1024f64.powi(3)) as u64;
            Result { freed, skipped: 0, note }
        }
    }
}

/// The last `n` bytes of `s`, moved forward to the next character boundary. DISM's text is not UTF-8
/// (German umlauts arrive as replacement characters of 3 bytes), so cutting at a fixed byte could
/// land inside a character and crash the cleanup.
fn keep_tail(s: &str, n: usize) -> String {
    let mut cut = s.len().saturating_sub(n);
    while cut < s.len() && !s.is_char_boundary(cut) {
        cut += 1;
    }
    s[cut..].to_string()
}

/// last "12.3%" in DISM's output
fn last_percent(s: &str) -> Option<f32> {
    let i = s.rfind('%')?;
    // digits, '.' and ',' directly before the '%' (spaces in between are skipped, some languages print "12,3 %")
    let num: String = s[..i].chars().rev().skip_while(|c| c.is_whitespace() || *c == '\u{a0}' || *c == '\u{fffd}').take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',').collect::<Vec<char>>().into_iter().rev().collect();
    num.replace(',', ".").parse().ok()
}

pub fn fmt(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1024f64.powi(3) {
        format!("{:.2} GB", b / 1024f64.powi(3))
    } else if b >= 1024f64.powi(2) {
        format!("{:.0} MB", b / 1024f64.powi(2))
    } else {
        format!("{:.0} KB", b / 1024.0)
    }
}
