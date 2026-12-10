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
    Files { dirs: Vec<PathBuf>, min_age_days: u64, only: Option<&'static [&'static str]>, recursive: bool },
    /// Microsoft's own component store cleanup (superseded Windows Update files)
    Dism,
    /// Microsoft's own cmdlet for the Delivery Optimization cache
    DeliveryOpt,
}

#[derive(Clone)]
pub struct Cat {
    #[allow(dead_code)]
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub default_on: bool,
    pub how: How,
}

fn env(v: &str) -> PathBuf {
    std::env::var_os(v).map(PathBuf::from).unwrap_or_default()
}

pub fn categories() -> Vec<Cat> {
    let win = env("SystemRoot");
    let win = if win.as_os_str().is_empty() { PathBuf::from(r"C:\Windows") } else { win };
    let local = env("LOCALAPPDATA");
    let pdata = env("ProgramData");
    vec![
        Cat {
            id: "user_temp",
            name: "Your temporary files",
            desc: "Leftovers from installers and apps in your Temp folder. Only files older than 1 day, files in use are skipped.",
            default_on: true,
            how: How::Files { dirs: vec![std::env::temp_dir()], min_age_days: 1, only: None, recursive: true },
        },
        Cat {
            id: "win_temp",
            name: "Windows temporary files",
            desc: "The Windows Temp folder. Only files older than 1 day, files in use are skipped.",
            default_on: true,
            how: How::Files { dirs: vec![win.join("Temp")], min_age_days: 1, only: None, recursive: true },
        },
        Cat {
            id: "win_update",
            name: "Old Windows Update files",
            desc: "Removes update files that newer updates have replaced, with Microsoft's own tool (DISM component cleanup, same as Disk Cleanup's \"Windows Update Cleanup\"). Runs last and can take 5-30 minutes, progress is shown. Recent updates stay uninstallable. Closing Floppa Boost meanwhile is safe: Windows finishes it in the background.",
            default_on: true,
            how: How::Dism,
        },
        Cat {
            id: "delivery_opt",
            name: "Delivery Optimization cache",
            desc: "Downloaded update pieces Windows keeps to share. Cleared with Microsoft's own command, Windows re-downloads anything it still needs.",
            default_on: true,
            how: How::DeliveryOpt,
        },
        Cat {
            id: "wer",
            name: "Error reports",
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
                min_age_days: 0,
                only: None,
                recursive: true,
            },
        },
        Cat {
            id: "logs",
            name: "Old Windows log files",
            desc: "Component servicing logs (CBS) older than 7 days. The current log is kept.",
            default_on: true,
            how: How::Files { dirs: vec![win.join(r"Logs\CBS")], min_age_days: 7, only: Some(&[".log", ".cab"]), recursive: false },
        },
        Cat {
            id: "thumbs",
            name: "Thumbnail cache",
            desc: "Picture and video previews in Explorer. Windows rebuilds them when you open a folder. Files Explorer is using are skipped.",
            default_on: true,
            how: How::Files { dirs: vec![local.join(r"Microsoft\Windows\Explorer")], min_age_days: 0, only: Some(&["thumbcache_"]), recursive: false },
        },
        Cat {
            id: "dumps",
            name: "Crash dumps",
            desc: "Memory dumps from crashes and bluescreens. Keep them if you are still trying to find the cause of a crash.",
            default_on: false,
            how: How::Files {
                dirs: vec![win.join("Minidump"), local.join("CrashDumps"), win.join("LiveKernelReports")],
                min_age_days: 0,
                only: None,
                recursive: true,
            },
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

/// Walks a folder. `delete` = actually delete; returns (bytes, files, skipped).
fn walk(dir: &Path, min_age_days: u64, only: Option<&[&str]>, recursive: bool, delete: bool, depth: u32) -> (u64, u64, u64) {
    let (mut bytes, mut files, mut skipped) = (0u64, 0u64, 0u64);
    if depth > 32 {
        return (0, 0, 0);
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return (0, 0, 0) };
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
                let (b, f, s) = walk(&p, min_age_days, only, recursive, delete, depth + 1);
                bytes += b;
                files += f;
                skipped += s;
                if delete {
                    // removes the folder only if it is empty now
                    let _ = std::fs::remove_dir(&p);
                }
            }
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if !matches(&name, only) || !old_enough(&meta, min_age_days) {
            continue;
        }
        if delete {
            if std::fs::remove_file(&p).is_ok() {
                bytes += meta.len();
                files += 1;
            } else {
                skipped += 1; // in use or protected: left alone
            }
        } else {
            bytes += meta.len();
            files += 1;
        }
    }
    (bytes, files, skipped)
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
    /// None = size only known after cleaning (DISM)
    pub bytes: Option<u64>,
    pub files: u64,
}

pub fn scan(c: &Cat) -> Scan {
    match &c.how {
        How::Files { dirs, min_age_days, only, recursive } => {
            let (mut b, mut f) = (0, 0);
            for d in dirs {
                let (bb, ff, _) = walk(d, *min_age_days, *only, *recursive, false, 0);
                b += bb;
                f += ff;
            }
            Scan { bytes: Some(b), files: f }
        }
        How::DeliveryOpt => {
            let (b, f, _) = walk(&delivery_dir(), 0, None, true, false, 0);
            Scan { bytes: Some(b), files: f }
        }
        How::Dism => Scan { bytes: None, files: 0 },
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

pub fn clean(c: &Cat, progress: &mut dyn FnMut(String)) -> Result {
    match &c.how {
        How::Files { dirs, min_age_days, only, recursive } => {
            let (mut b, mut s) = (0, 0);
            for d in dirs {
                let (bb, _, ss) = walk(d, *min_age_days, *only, *recursive, true, 0);
                b += bb;
                s += ss;
            }
            Result { freed: b, skipped: s, note: String::new() }
        }
        How::DeliveryOpt => {
            let before = scan(c).bytes.unwrap_or(0);
            let r = ps("Delete-DeliveryOptimizationCache -Force");
            let after = scan(c).bytes.unwrap_or(0);
            Result { freed: before.saturating_sub(after), skipped: 0, note: r.err().unwrap_or_default() }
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
