//! Small, safe wrapper around the Windows registry (64-bit view).

use serde::{Deserialize, Serialize};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Registry::*;

/// names match the Windows hive names (HKEY_CURRENT_USER ...) and are stored in backup.json, so they stay
#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum Root {
    HKCU,
    HKLM,
    HKU,
}

impl Root {
    fn hkey(self) -> HKEY {
        match self {
            Root::HKCU => HKEY_CURRENT_USER,
            Root::HKLM => HKEY_LOCAL_MACHINE,
            Root::HKU => HKEY_USERS,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Val {
    Dword(u32),
    Str(String),
    Bin(Vec<u8>),
    /// value does not exist
    Missing,
}

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct Key(HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

fn open(root: Root, path: &str, write: bool) -> Option<Key> {
    let p = w(path);
    let mut h: HKEY = std::ptr::null_mut();
    unsafe {
        let r = if write {
            RegCreateKeyExW(root.hkey(), p.as_ptr(), 0, std::ptr::null(), 0, KEY_READ | KEY_WRITE | KEY_WOW64_64KEY, std::ptr::null(), &mut h, std::ptr::null_mut())
        } else {
            RegOpenKeyExW(root.hkey(), p.as_ptr(), 0, KEY_READ | KEY_WOW64_64KEY, &mut h)
        };
        if r == ERROR_SUCCESS { Some(Key(h)) } else { None }
    }
}

pub fn read(root: Root, path: &str, name: &str) -> Val {
    let Some(k) = open(root, path, false) else { return Val::Missing };
    let n = w(name);
    unsafe {
        let mut ty = 0u32;
        let mut size = 0u32;
        if RegQueryValueExW(k.0, n.as_ptr(), std::ptr::null(), &mut ty, std::ptr::null_mut(), &mut size) != ERROR_SUCCESS {
            return Val::Missing;
        }
        let mut buf = vec![0u8; size as usize + 2];
        if RegQueryValueExW(k.0, n.as_ptr(), std::ptr::null(), &mut ty, buf.as_mut_ptr(), &mut size) != ERROR_SUCCESS {
            return Val::Missing;
        }
        buf.truncate(size as usize);
        match ty {
            REG_DWORD if buf.len() >= 4 => Val::Dword(u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]])),
            REG_SZ | REG_EXPAND_SZ => {
                let u: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                let end = u.iter().position(|c| *c == 0).unwrap_or(u.len());
                Val::Str(String::from_utf16_lossy(&u[..end]))
            }
            _ => Val::Bin(buf),
        }
    }
}

pub fn write(root: Root, path: &str, name: &str, val: &Val) -> Result<(), String> {
    let n = w(name);
    if *val == Val::Missing {
        if let Some(k) = open(root, path, true) {
            let r = unsafe { RegDeleteValueW(k.0, n.as_ptr()) };
            if r != ERROR_SUCCESS && r != ERROR_FILE_NOT_FOUND {
                return Err(format!("could not delete {path}\\{name} (error {r})"));
            }
        }
        return Ok(());
    }
    let k = open(root, path, true).ok_or_else(|| format!("could not open {path} (run as administrator?)"))?;
    let (ty, data): (u32, Vec<u8>) = match val {
        Val::Dword(d) => (REG_DWORD, d.to_le_bytes().to_vec()),
        Val::Str(s) => (REG_SZ, w(s).iter().flat_map(|c| c.to_le_bytes()).collect()),
        Val::Bin(b) => (REG_BINARY, b.clone()),
        Val::Missing => unreachable!(),
    };
    let r = unsafe { RegSetValueExW(k.0, n.as_ptr(), 0, ty, data.as_ptr(), data.len() as u32) };
    if r == ERROR_SUCCESS { Ok(()) } else { Err(format!("could not write {path}\\{name} (error {r})")) }
}

/// All value names (+ data) of a key.
pub fn values(root: Root, path: &str) -> Vec<(String, Val)> {
    let Some(k) = open(root, path, false) else { return vec![] };
    let mut out = Vec::new();
    let mut i = 0u32;
    loop {
        let mut name = vec![0u16; 16384];
        let mut len = name.len() as u32;
        let r = unsafe {
            RegEnumValueW(k.0, i, name.as_mut_ptr(), &mut len, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())
        };
        if r != ERROR_SUCCESS {
            break;
        }
        let n = String::from_utf16_lossy(&name[..len as usize]);
        let v = read(root, path, &n);
        out.push((n, v));
        i += 1;
    }
    out
}

/// names of the subkeys of a key (empty if it doesn't exist)
pub fn subkeys(root: Root, path: &str) -> Vec<String> {
    let Some(k) = open(root, path, false) else { return vec![] };
    let mut out = Vec::new();
    let mut i = 0u32;
    loop {
        let mut name = vec![0u16; 512];
        let mut len = name.len() as u32;
        let r = unsafe { RegEnumKeyExW(k.0, i, name.as_mut_ptr(), &mut len, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) };
        if r != ERROR_SUCCESS {
            break;
        }
        out.push(String::from_utf16_lossy(&name[..len as usize]));
        i += 1;
    }
    out
}

/// true if the key exists
pub fn key_exists(root: Root, path: &str) -> bool {
    open(root, path, false).is_some()
}
