//! THE FINALS crash reports (read only): the game's crash reporter writes one folder per crash to
//! %LOCALAPPDATA%\Discovery\Saved\Crashes\UECC-Windows-<id>\ with a CrashContext.runtime-xml inside.
//! Floppa Boost only reads them to list when the game crashed, on which game version and what kind of
//! crash it was. Nothing is sent anywhere and nothing touches the running game.

use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Crash {
    /// seconds since 1970-01-01 (UTC)
    pub unix: i64,
    /// e.g. "12.07" (from discovery_12.07.x-CL-...)
    pub version: String,
    /// plain words, e.g. "Graphics device stopped (GPU crash)"
    pub kind: String,
    /// the game's own error line, shortened
    pub detail: String,
    pub folder: PathBuf,
}

pub fn folder() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default().join(r"Discovery\Saved\Crashes")
}

fn tag<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<{name}>");
    let i = xml.find(&open)? + open.len();
    let j = xml[i..].find('<')? + i;
    Some(xml[i..j].trim())
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// reads one CrashContext.runtime-xml; None if it is not a crash report. `file_time` (seconds since
/// 1970) is used when the report has no TimeOfCrash (older game versions)
pub fn parse(xml: &str, folder: PathBuf, file_time: i64) -> Option<Crash> {
    tag(xml, "CrashGUID").or(tag(xml, "BuildVersion"))?;
    // TimeOfCrash: .NET ticks (100 ns since 0001-01-01 UTC)
    let unix = match tag(xml, "TimeOfCrash").and_then(|t| t.parse::<i64>().ok()) {
        Some(ticks) => ticks / 10_000_000 - 62_135_596_800,
        None => file_time,
    };
    let build = tag(xml, "BuildVersion").unwrap_or("");
    let version = build
        .strip_prefix("discovery_")
        .map(|v| v.split("-CL-").next().unwrap_or(v).trim_end_matches(".x").to_string())
        .unwrap_or_else(|| build.to_string());
    let msg = unescape(tag(xml, "ErrorMessage").unwrap_or(""));
    let ctype = tag(xml, "CrashType").unwrap_or("");
    let kind = if msg.contains("DEVICE_REMOVED") || msg.contains("DEVICE_HUNG") || msg.contains("DEVICE_RESET") || ctype == "GPUCrash" {
        "Graphics device stopped (GPU crash)"
    } else if msg.contains("OUT_OF_MEMORY") || msg.contains("Out of memory") || msg.contains("Ran out of memory") || tag(xml, "IsOOM") == Some("true") {
        "Out of memory"
    } else if msg.contains("ACCESS_VIOLATION") {
        "Game error (access violation)"
    } else if ctype == "Hang" || msg.contains("Hang detected") {
        "Game froze (hang)"
    } else if tag(xml, "IsAssert") == Some("true") || tag(xml, "IsEnsure") == Some("true") {
        "Game error (check failed)"
    } else {
        "Game crash"
    }
    .to_string();
    let first = msg.lines().next().unwrap_or("").trim();
    let detail = if first.chars().count() > 140 { format!("{}...", first.chars().take(140).collect::<String>()) } else { first.to_string() };
    Some(Crash { unix, version, kind, detail, folder })
}

/// all crash reports, newest first
pub fn scan() -> Vec<Crash> {
    let mut v: Vec<Crash> = std::fs::read_dir(folder())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let p = e.path();
            let f = p.join("CrashContext.runtime-xml");
            let xml = std::fs::read(&f).ok()?;
            let mtime = std::fs::metadata(&f).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
            let text = String::from_utf8_lossy(&xml);
            // the game can crash before its reporter finished the file (then it is all zeros):
            // still a crash, just without details
            parse(&text, p.clone(), mtime).or_else(|| {
                (!text.contains('<')).then(|| Crash { unix: mtime, version: "?".into(), kind: "Game crash (report incomplete)".into(), detail: String::new(), folder: p })
            })
        })
        .collect();
    v.sort_by_key(|c| std::cmp::Reverse(c.unix));
    v
}

/// "2026-12-10 08:48" in local time (offset taken from the clock now)
pub fn local(unix: i64, offset_secs: i64) -> String {
    let t = unix + offset_secs;
    let days = t.div_euclid(86_400);
    let secs = t.rem_euclid(86_400);
    // civil-from-days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", secs / 3600, secs % 3600 / 60)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// local time minus UTC, in seconds, as the clock says right now
pub fn utc_offset() -> i64 {
    use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
    let (mut l, mut u) = unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
    unsafe {
        GetLocalTime(&mut l);
        GetSystemTime(&mut u);
    }
    let secs = |s: &windows_sys::Win32::Foundation::SYSTEMTIME| {
        days_from_civil(s.wYear as i64, s.wMonth as i64, s.wDay as i64) * 86_400 + s.wHour as i64 * 3600 + s.wMinute as i64 * 60
    };
    secs(&l) - secs(&u)
}
