//! Steam's per-account settings file (userdata\<id>\config\localconfig.vdf), used for one optional
//! THE FINALS boost: the Steam overlay off for THE FINALS only (the same as unticking "Enable the Steam
//! Overlay while in-game" in the game's Steam properties). Steam keeps this file in memory and writes
//! it when it exits, so it is only changed while Steam is closed. A copy of the file is kept before
//! the first change.

use std::path::PathBuf;

pub const FINALS_APP: &str = "2073850";
pub const OVERLAY_KEY: &str = "OverlayAppEnable";

#[derive(Debug)]
enum Tok {
    Str(usize, usize, String), // start of the opening quote, end after the closing quote, text
    Open,
    Close(usize),
}

fn tokens(s: &str) -> Vec<Tok> {
    let b = s.as_bytes();
    let mut v = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                let start = i;
                i += 1;
                let mut text = String::new();
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' && i + 1 < b.len() {
                        text.push(b[i + 1] as char);
                        i += 2;
                        continue;
                    }
                    // copy whole UTF-8 characters
                    let ch = s[i..].chars().next().unwrap_or('?');
                    text.push(ch);
                    i += ch.len_utf8();
                }
                i += 1;
                v.push(Tok::Str(start, i.min(b.len()), text));
            }
            b'{' => {
                v.push(Tok::Open);
                i += 1;
            }
            b'}' => {
                v.push(Tok::Close(i));
                i += 1;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    v
}

/// where a block is: position of its "{", of its "}", and its keys (name, value span) directly inside it
struct Block {
    close: usize,
    values: Vec<(String, usize, usize)>,
}

/// finds the block at `path` (keys compared without case, like Steam does)
fn find(s: &str, path: &[&str]) -> Option<Block> {
    let t = tokens(s);
    let mut stack: Vec<String> = Vec::new();
    let mut target: Option<usize> = None; // depth of the found block
    let mut values = Vec::new();
    let mut i = 0;
    while i < t.len() {
        match &t[i] {
            Tok::Str(_, _, k) => match t.get(i + 1) {
                Some(Tok::Open) => {
                    stack.push(k.clone());
                    if target.is_none() && stack.len() == path.len() && stack.iter().zip(path).all(|(a, b)| a.eq_ignore_ascii_case(b)) {
                        target = Some(stack.len());
                    }
                    i += 2;
                    continue;
                }
                Some(Tok::Str(vs, ve, _)) => {
                    if target == Some(stack.len()) {
                        values.push((k.clone(), *vs, *ve));
                    }
                    i += 2;
                    continue;
                }
                _ => {}
            },
            Tok::Close(p) => {
                if target == Some(stack.len()) {
                    return Some(Block { close: *p, values });
                }
                stack.pop();
            }
            Tok::Open => {}
        }
        i += 1;
    }
    None
}

/// the value of `key` in the block at `path`
pub fn get(s: &str, path: &[&str], key: &str) -> Option<String> {
    let b = find(s, path)?;
    let (_, vs, ve) = b.values.iter().find(|(k, _, _)| k.eq_ignore_ascii_case(key))?;
    let raw = &s[*vs + 1..ve - 1];
    Some(raw.replace("\\\"", "\"").replace("\\\\", "\\"))
}

fn line_start(s: &str, pos: usize) -> usize {
    s[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0)
}

/// sets (Some) or removes (None) `key` in the block at `path`. A missing last block is created inside
/// its parent; None comes back when not even the parent exists (the file is not what we expect).
pub fn set(s: &str, path: &[&str], key: &str, value: Option<&str>) -> Option<String> {
    let tabs = |n: usize| "\t".repeat(n);
    match find(s, path) {
        Some(b) => {
            let existing = b.values.iter().find(|(k, _, _)| k.eq_ignore_ascii_case(key));
            match (existing, value) {
                (Some((_, vs, ve)), Some(v)) => Some(format!("{}\"{}\"{}", &s[..*vs], v, &s[*ve..])),
                (Some((_, vs, ve)), None) => {
                    // remove the whole line "key" "value"
                    let ls = line_start(s, *vs);
                    let le = s[*ve..].find('\n').map(|i| ve + i + 1).unwrap_or(s.len());
                    Some(format!("{}{}", &s[..ls], &s[le..]))
                }
                (None, Some(v)) => {
                    let at = line_start(s, b.close);
                    Some(format!("{}{}\"{}\"\t\t\"{}\"\n{}", &s[..at], tabs(path.len()), key, v, &s[at..]))
                }
                (None, None) => Some(s.to_string()),
            }
        }
        None => {
            if value.is_none() {
                return Some(s.to_string());
            }
            let (last, parent) = path.split_last()?;
            let p = find(s, parent)?;
            let at = line_start(s, p.close);
            let d = parent.len();
            let block = format!(
                "{}\"{}\"\n{}{{\n{}\"{}\"\t\t\"{}\"\n{}}}\n",
                tabs(d),
                last,
                tabs(d),
                tabs(d + 1),
                key,
                value.unwrap_or_default(),
                tabs(d)
            );
            Some(format!("{}{}{}", &s[..at], block, &s[at..]))
        }
    }
}

/// path of the per-game Steam settings for THE FINALS inside localconfig.vdf
pub fn app_path() -> [&'static str; 3] {
    ["UserLocalConfigStore", "apps", FINALS_APP]
}

/// whether this Steam account has played or installed THE FINALS
pub fn has_finals(s: &str) -> bool {
    find(s, &["UserLocalConfigStore", "Software", "Valve", "Steam", "apps", FINALS_APP]).is_some()
}

/// Steam's install folder(s) from the registry
fn steam_roots() -> Vec<PathBuf> {
    use crate::reg::{self, Root, Val};
    let mut v = Vec::new();
    for (root, path, name) in [(Root::HKCU, r"Software\Valve\Steam", "SteamPath"), (Root::HKLM, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath")] {
        if let Val::Str(s) = reg::read(root, path, name) {
            let p = PathBuf::from(s.replace('/', "\\"));
            if !v.iter().any(|x: &PathBuf| x.to_string_lossy().eq_ignore_ascii_case(&p.to_string_lossy())) {
                v.push(p);
            }
        }
    }
    v
}

/// localconfig.vdf of every Steam account on this PC that has THE FINALS
pub fn finals_configs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for root in steam_roots() {
        for e in std::fs::read_dir(root.join("userdata")).into_iter().flatten().flatten() {
            let f = e.path().join("config").join("localconfig.vdf");
            if let Ok(s) = std::fs::read_to_string(&f) {
                if has_finals(&s) {
                    out.push(f);
                }
            }
        }
    }
    out
}

pub fn steam_running() -> bool {
    let Ok(o) = crate::run::run("tasklist", &["/fo", "csv", "/nh"], 10) else { return false };
    o.stdout.lines().filter_map(|l| l.split(',').next()).map(|n| n.trim_matches('"').to_lowercase()).any(|n| n == "steam.exe" || n == "steamwebhelper.exe")
}

/// writes the file through a temporary file, so a crash never leaves half a file
pub fn write(f: &std::path::Path, text: &str) -> Result<(), String> {
    let tmp = f.with_extension("vdf.floppaboost-tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("couldn't write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, f).map_err(|e| format!("couldn't replace {}: {e}", f.display()))
}
