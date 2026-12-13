//! Read-only system checks: they never change anything.
//! - real runtime state of GPU scheduling (asked from the graphics kernel, not the registry)
//! - Memory Integrity really running (not just switched on and waiting for a restart)
//! - free disk space, SSD or HDD, monitor refresh rate, GPU driver age, page file

use crate::reg::{self, Root, Val};
use std::ffi::c_void;

// ---------------- GPU scheduling (HAGS) runtime state ----------------

#[repr(C)]
struct AdapterInfo {
    h: u32,
    luid_low: u32,
    luid_high: i32,
    sources: u32,
    precise: i32,
}
#[repr(C)]
struct EnumAdapters2 {
    num: u32,
    adapters: *mut AdapterInfo,
}
#[repr(C)]
struct QueryAdapterInfo {
    h: u32,
    ty: u32,
    data: *mut c_void,
    size: u32,
}

const KMTQAITYPE_WDDM_2_7_CAPS: u32 = 70;
const KMTQAITYPE_WDDM_2_9_CAPS: u32 = 74;

pub struct Hags {
    pub supported: bool,
    pub enabled: bool,
}

/// Asks the graphics kernel (like Windows Settings does) whether GPU scheduling is supported and
/// active right now. None = could not ask (very old driver): fall back to the registry.
pub fn hags_runtime() -> Option<Hags> {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    unsafe {
        let name: Vec<u16> = "gdi32.dll\0".encode_utf16().collect();
        let lib = LoadLibraryW(name.as_ptr());
        if lib.is_null() {
            return None;
        }
        let en = GetProcAddress(lib, c"D3DKMTEnumAdapters2".as_ptr().cast())?;
        let qa = GetProcAddress(lib, c"D3DKMTQueryAdapterInfo".as_ptr().cast())?;
        let cl = GetProcAddress(lib, c"D3DKMTCloseAdapter".as_ptr().cast())?;
        let en: unsafe extern "system" fn(*mut EnumAdapters2) -> i32 = std::mem::transmute(en);
        let qa: unsafe extern "system" fn(*const QueryAdapterInfo) -> i32 = std::mem::transmute(qa);
        let cl: unsafe extern "system" fn(*const u32) -> i32 = std::mem::transmute(cl);

        let mut e = EnumAdapters2 { num: 0, adapters: std::ptr::null_mut() };
        if en(&mut e) < 0 || e.num == 0 {
            return None;
        }
        let mut list: Vec<AdapterInfo> = (0..e.num).map(|_| AdapterInfo { h: 0, luid_low: 0, luid_high: 0, sources: 0, precise: 0 }).collect();
        e.adapters = list.as_mut_ptr();
        if en(&mut e) < 0 {
            return None;
        }
        let mut answered = false;
        let mut out = Hags { supported: false, enabled: false };
        for a in list.iter().take(e.num as usize) {
            let mut caps: u32 = 0;
            // WDDM 2.9+: bits 0-1 support state (0 = not supported), bit 2 enabled
            let q = QueryAdapterInfo { h: a.h, ty: KMTQAITYPE_WDDM_2_9_CAPS, data: &mut caps as *mut u32 as *mut c_void, size: 4 };
            if qa(&q) >= 0 {
                answered = true;
                out.supported |= caps & 0b11 != 0;
                out.enabled |= caps & 0b100 != 0;
            } else {
                // WDDM 2.7: bit 0 supported, bit 1 enabled
                let q = QueryAdapterInfo { h: a.h, ty: KMTQAITYPE_WDDM_2_7_CAPS, data: &mut caps as *mut u32 as *mut c_void, size: 4 };
                if qa(&q) >= 0 {
                    answered = true;
                    out.supported |= caps & 1 != 0;
                    out.enabled |= caps & 2 != 0;
                }
            }
            let h = a.h;
            cl(&h);
        }
        if answered { Some(out) } else { None }
    }
}

// ---------------- disks ----------------

#[derive(Clone)]
pub struct Disk {
    pub letter: char,
    pub label: &'static str,
    pub free_gb: f64,
    pub total_gb: f64,
    /// "SSD", "HDD" or "" if unknown
    pub media: String,
}

impl Disk {
    pub fn free_pct(&self) -> f64 {
        if self.total_gb > 0.0 { self.free_gb / self.total_gb * 100.0 } else { 0.0 }
    }
    /// 2 = good, 1 = getting low, 0 = too low
    pub fn grade(&self) -> u8 {
        let (gb, pct) = (self.free_gb, self.free_pct());
        if gb >= 50.0 && pct >= 15.0 {
            2
        } else if gb >= 25.0 && pct >= 10.0 {
            1
        } else {
            0
        }
    }
}

pub fn disk_space(letter: char) -> Option<(f64, f64)> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let root: Vec<u16> = format!("{letter}:\\\0").encode_utf16().collect();
    let (mut free, mut total, mut _tf) = (0u64, 0u64, 0u64);
    let ok = unsafe { GetDiskFreeSpaceExW(root.as_ptr(), &mut free, &mut total, &mut _tf) };
    if ok == 0 {
        return None;
    }
    let g = 1024f64.powi(3);
    Some((free as f64 / g, total as f64 / g))
}

// ---------------- slow checks (PowerShell, run in the background) ----------------

#[derive(Clone, Default)]
pub struct Slow {
    /// RAM sticks: (count, DDR generation 4/5/0, configured MT/s, rated MT/s)
    pub ram: Option<(u32, u32, u32, u32)>,
    /// biggest background apps right now: (name, MB), Windows parts and the game excluded
    pub heavy: Vec<(String, u64)>,
    /// total CPU load while Floppa Boost is open (= roughly idle)
    pub cpu_load: Option<f64>,
    /// Memory Integrity actually running (None = could not ask Windows)
    pub hvci_running: Option<bool>,
    /// boot setting "hypervisorlaunchtype Off" (None = could not read it)
    pub hv_launch_off: Option<bool>,
    /// drive letter -> "SSD" / "HDD"
    pub media: Vec<(char, String)>,
    /// apps using the graphics card right now: (name, % of one GPU engine, summed)
    pub gpu: Vec<(String, u32)>,
    /// CPU "% Performance Limit": below 100 = held back by power or heat limits
    pub cpu_limit: Option<u32>,
    /// NVIDIA GPU PCIe lanes: (gpu name, current width, max width)
    pub pcie: Option<(String, u32, u32)>,
    /// dual-CCD X3D only: (V-Cache optimizer service state, Xbox Game Bar installed)
    pub x3d: Option<(String, bool)>,
    /// drive letter -> bus type (NVMe, SATA, USB, ...)
    pub bus: Vec<(char, String)>,
    /// drive letters that hold a page file
    pub pagefile_drives: Vec<char>,
    /// connected network: Some(true) = only Wi-Fi is connected, Some(false) = wired
    pub wifi_only: Option<bool>,
    /// AMD CPUs only: installed AMD Chipset Software version ("" = not installed)
    pub amd_chipset: Option<String>,
    /// running apps known to cost FPS: (process, advice)
    pub fps_apps: Vec<(String, &'static str)>,
}

pub fn slow_checks(letters: &[char]) -> Slow {
    let mut script = String::from(
        "try { $m = @(Get-CimInstance Win32_PhysicalMemory -ErrorAction Stop); 'ram=' + $m.Count + '|' + $m[0].SMBIOSMemoryType + '|' + $m[0].ConfiguredClockSpeed + '|' + $m[0].Speed } catch {}\n\
         try { $c = 'Win32_PerfFormattedData_Counters_ProcessorInformation'; $null = Get-CimInstance $c -ErrorAction Stop; Start-Sleep -Milliseconds 700; 'plimit=' + (Get-CimInstance $c -ErrorAction Stop | Where-Object { $_.Name -eq '_Total' }).PercentPerformanceLimit } catch {}\n\
         try { $up = @(Get-NetAdapter -Physical -ErrorAction Stop | Where-Object Status -eq 'Up'); if ($up.Count) { 'wifi=' + [int](@($up | Where-Object { $_.NdisPhysicalMedium -ne 9 }).Count -eq 0) } } catch {}\n\
         try { Get-CimInstance Win32_PageFileUsage -ErrorAction Stop | ForEach-Object { 'pf=' + $_.Name.Substring(0,1) } } catch {}\n\
         try { $g = Get-CimInstance -Namespace root\\Microsoft\\Windows\\DeviceGuard -ClassName Win32_DeviceGuard -ErrorAction Stop; 'hvci=' + [int]($g.SecurityServicesRunning -contains 2) } catch {}\n",
    );
    for l in letters {
        script.push_str(&format!(
            "try {{ $p = Get-Partition -DriveLetter {l} -ErrorAction Stop; $d = Get-PhysicalDisk | Where-Object {{ $_.DeviceId -eq [string]$p.DiskNumber }}; 'media{l}=' + $d.MediaType; 'bus{l}=' + $d.BusType }} catch {{}}\n"
        ));
    }
    let amd = crate::tweaks::cpu_name().to_uppercase().contains("AMD");
    if amd {
        script.push_str("$v = Get-ItemProperty 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*','HKLM:\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*' -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like 'AMD Chipset Software*' } | Select-Object -First 1; 'amdchip=' + $v.DisplayVersion\n");
    }
    let x3d = crate::tweaks::dual_ccd_x3d();
    if x3d {
        script.push_str("try { 'x3dsvc=' + (Get-Service amd3dvcacheSvc -ErrorAction Stop).Status } catch { 'x3dsvc=Missing' }\n");
        script.push_str("'gamebar=' + [int]([bool](Get-AppxPackage Microsoft.XboxGamingOverlay -ErrorAction SilentlyContinue))\n");
    }
    // PCIe lanes of every graphics card, from Windows' device properties (any vendor).
    // Walks up from the GPU through bridges of the same vendor (AMD cards have an internal
    // switch), so the last same-vendor device is where the card meets the motherboard.
    script.push_str(r#"try { Get-PnpDevice -Class Display -PresentOnly -ErrorAction Stop | Where-Object { $_.InstanceId -like 'PCI\*' } | ForEach-Object { $n = $_.FriendlyName; $id = $_.InstanceId; for ($i = 0; $i -lt 4 -and $id; $i++) { $c = (Get-PnpDeviceProperty -InstanceId $id -KeyName DEVPKEY_PciDevice_CurrentLinkWidth -ErrorAction SilentlyContinue).Data; $m = (Get-PnpDeviceProperty -InstanceId $id -KeyName DEVPKEY_PciDevice_MaxLinkWidth -ErrorAction SilentlyContinue).Data; $v = if ($id -match 'VEN_([0-9A-F]{4})') { $matches[1] } else { '' }; 'lane=' + $n + '|' + $i + '|' + $v + '|' + $c + '|' + $m; $id = (Get-PnpDeviceProperty -InstanceId $id -KeyName DEVPKEY_Device_Parent -ErrorAction SilentlyContinue).Data } } } catch {}
"#);
    let out = crate::run::ps(&script, 30);
    let mut s = Slow { hv_launch_off: hypervisor_launch_off(), ..Default::default() };
    let mut lanes: Vec<Lane> = Vec::new();
    s.fps_apps = fps_apps();
    let mut x3d_svc = None;
    let mut gamebar = None;
    s.cpu_load = cpu_load();
    s.heavy = heavy_apps();
    s.gpu = gpu_apps();
    s.pcie = nvidia_pcie(); // fallback; replaced below by Windows' own data when available
    if let Ok(o) = out {
        for line in o.stdout.lines() {
            let line = line.trim();
            if let Some(v) = line.strip_prefix("ram=") {
                let p: Vec<u32> = v.split('|').map(|x| x.trim().parse().unwrap_or(0)).collect();
                if p.len() == 4 && p[0] > 0 {
                    let gen = match p[1] { 26 => 4, 34 => 5, _ => 0 };
                    s.ram = Some((p[0], gen, p[2], p[3]));
                }
            } else if let Some(rest) = line.strip_prefix("bus") {
                let mut it = rest.splitn(2, '=');
                if let (Some(l), Some(b)) = (it.next().and_then(|x| x.chars().next()), it.next()) {
                    s.bus.push((l.to_ascii_uppercase(), b.trim().to_string()));
                }
            } else if let Some(v) = line.strip_prefix("pf=") {
                if let Some(c) = v.trim().chars().next() {
                    s.pagefile_drives.push(c.to_ascii_uppercase());
                }
            } else if let Some(v) = line.strip_prefix("lane=") {
                let p: Vec<&str> = v.split('|').collect();
                if p.len() == 5 {
                    lanes.push((p[0].to_string(), p[1].parse().unwrap_or(9), p[2].to_uppercase(), p[3].trim().parse().ok(), p[4].trim().parse().ok()));
                }
            } else if let Some(v) = line.strip_prefix("wifi=") {
                s.wifi_only = Some(v.trim() == "1");
            } else if let Some(v) = line.strip_prefix("amdchip=") {
                s.amd_chipset = Some(v.trim().to_string());
            } else if let Some(v) = line.strip_prefix("x3dsvc=") {
                x3d_svc = Some(v.trim().to_string());
            } else if let Some(v) = line.strip_prefix("gamebar=") {
                gamebar = Some(v.trim() == "1");
            } else if let Some(v) = line.strip_prefix("plimit=") {
                // 0 = no sample yet; above 100 = turbo headroom reported by some CPUs
                s.cpu_limit = v.trim().parse::<u32>().ok().filter(|v| *v > 0);
            } else if let Some(v) = line.strip_prefix("hvci=") {
                s.hvci_running = Some(v == "1");
            } else if let Some(rest) = line.strip_prefix("media") {
                let mut it = rest.splitn(2, '=');
                if let (Some(l), Some(m)) = (it.next().and_then(|x| x.chars().next()), it.next()) {
                    let m = m.trim();
                    if m == "SSD" || m == "HDD" {
                        s.media.push((l, m.to_string()));
                    }
                }
            }
        }
    }
    if let Some(l) = pcie_from_lanes(&lanes) {
        s.pcie = Some(l);
    }
    if x3d {
        s.x3d = Some((x3d_svc.unwrap_or_else(|| "Unknown".into()), gamebar.unwrap_or(true)));
    }
    s
}

/// From the chain GPU -> parent -> ...: the outermost device of the GPU's own vendor is the card's
/// link to the motherboard. Skipped for Intel GPUs (Intel CPU root ports share the vendor id).
/// (device name, link width, link speed, max width, max speed) of one PCIe device
type Lane = (String, u32, String, Option<u32>, Option<u32>);

fn pcie_from_lanes(lanes: &[Lane]) -> Option<(String, u32, u32)> {
    let mut names: Vec<&String> = lanes.iter().map(|l| &l.0).collect();
    names.dedup();
    let mut worst: Option<(String, u32, u32)> = None;
    for name in names {
        let mut chain: Vec<_> = lanes.iter().filter(|l| &l.0 == name).collect();
        chain.sort_by_key(|l| l.1);
        let Some(first) = chain.first() else { continue };
        let ven = first.2.clone();
        if ven.is_empty() || ven == "8086" || name.to_lowercase().contains("microsoft") {
            continue;
        }
        let mut edge = None;
        for l in &chain {
            if l.2 != ven {
                break;
            }
            if let (Some(c), Some(m)) = (l.3, l.4) {
                if c > 0 && m > 0 {
                    edge = Some((c, m));
                }
            }
        }
        if let Some((c, m)) = edge {
            let better = match &worst {
                Some((_, wc, wm)) => (c as f64 / m as f64) < (*wc as f64 / *wm as f64),
                None => true,
            };
            if better {
                worst = Some((name.clone(), c, m));
            }
        }
    }
    worst
}

/// "7.01.08.129" style versions compared number by number
pub fn version_at_least(v: &str, min: &str) -> bool {
    let p = |x: &str| x.split('.').map(|n| n.trim().parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    let (a, b) = (p(v), p(min));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    true
}

/// Running apps that are known to cost FPS in games, with what to do about them.
/// Reads the process list only (tasklist); nothing is opened or touched.
pub fn fps_apps() -> Vec<(String, &'static str)> {
    const KNOWN: &[(&str, &str, &str)] = &[
        ("wallpaper32.exe", "Wallpaper Engine", "animated wallpaper keeps using the GPU: in its settings set \"Other application fullscreen\" and \"Other application focused\" to Pause"),
        ("wallpaper64.exe", "Wallpaper Engine", "animated wallpaper keeps using the GPU: in its settings set \"Other application fullscreen\" and \"Other application focused\" to Pause"),
        ("lively.exe", "Lively Wallpaper", "animated wallpaper: set it to pause while a fullscreen app or game runs"),
        ("overwolf.exe", "Overwolf", "injects overlays and apps alongside games: close it before playing unless you use one of its apps"),
    ];
    let Ok(o) = crate::run::run("tasklist", &["/fo", "csv", "/nh"], 10) else { return vec![] };
    let names: Vec<String> = o.stdout.lines().filter_map(|l| l.split(',').next()).map(|n| n.trim_matches('"').to_lowercase()).collect();
    let mut v: Vec<(String, &'static str)> = Vec::new();
    for (exe, label, advice) in KNOWN {
        if names.iter().any(|n| n == exe) && !v.iter().any(|(l, _)| l == label) {
            v.push((label.to_string(), advice));
        }
    }
    v
}

// ---------------- monitor refresh rate ----------------

pub struct Refresh {
    pub current: u32,
    pub max: u32,
    pub width: u32,
    pub height: u32,
}

/// Main monitor: current refresh rate vs the highest one it offers at the current resolution.
pub fn refresh_rate() -> Option<Refresh> {
    use windows_sys::Win32::Graphics::Gdi::*;
    unsafe {
        let mut cur: DEVMODEW = std::mem::zeroed();
        cur.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut cur) == 0 {
            return None;
        }
        let mut max = cur.dmDisplayFrequency;
        let mut i = 0u32;
        loop {
            let mut m: DEVMODEW = std::mem::zeroed();
            m.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            if EnumDisplaySettingsW(std::ptr::null(), i, &mut m) == 0 {
                break;
            }
            if m.dmPelsWidth == cur.dmPelsWidth && m.dmPelsHeight == cur.dmPelsHeight && m.dmDisplayFrequency > max {
                max = m.dmDisplayFrequency;
            }
            i += 1;
            if i > 5000 {
                break;
            }
        }
        Some(Refresh { current: cur.dmDisplayFrequency, max, width: cur.dmPelsWidth, height: cur.dmPelsHeight })
    }
}

/// Switches the main monitor to `hz` at the current resolution and colour depth.
/// `persist` false: for this Windows session only (a restart or sign-out brings the saved rate back),
/// used for the "does the picture look right?" trial. `persist` true: saved like in Windows Settings.
pub fn set_refresh_rate(hz: u32, persist: bool) -> Result<(), String> {
    use windows_sys::Win32::Graphics::Gdi::*;
    unsafe {
        let mut m: DEVMODEW = std::mem::zeroed();
        m.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut m) == 0 {
            return Err("could not read the current display mode".into());
        }
        m.dmDisplayFrequency = hz;
        m.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_BITSPERPEL | DM_DISPLAYFREQUENCY;
        // ask Windows first whether the monitor and graphics card accept this mode
        let test = ChangeDisplaySettingsExW(std::ptr::null(), &m, std::ptr::null_mut(), CDS_TEST, std::ptr::null());
        if test != DISP_CHANGE_SUCCESSFUL {
            return Err(format!("Windows does not accept {hz} Hz for this monitor (code {test})"));
        }
        let r = ChangeDisplaySettingsExW(std::ptr::null(), &m, std::ptr::null_mut(), if persist { CDS_UPDATEREGISTRY } else { 0 }, std::ptr::null());
        if r != DISP_CHANGE_SUCCESSFUL {
            return Err(format!("could not switch to {hz} Hz (code {r})"));
        }
        Ok(())
    }
}

// ---------------- GPU driver ----------------

pub struct Driver {
    pub gpu: String,
    pub version: String,
    /// (year, month, day)
    pub date: Option<(i32, u32, u32)>,
}

const DISPLAY_CLASS: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";

pub fn gpu_drivers() -> Vec<Driver> {
    let mut out = Vec::new();
    for i in 0..10 {
        let key = format!("{DISPLAY_CLASS}\\{i:04}");
        let Val::Str(desc) = reg::read(Root::HKLM, &key, "DriverDesc") else { continue };
        let low = desc.to_lowercase();
        if low.contains("basic display") || low.contains("basic render") || low.contains("virtual") || low.contains("parsec") {
            continue;
        }
        let version = match reg::read(Root::HKLM, &key, "DriverVersion") {
            Val::Str(v) => v,
            _ => String::new(),
        };
        // DriverDate is "M-D-YYYY"
        let date = match reg::read(Root::HKLM, &key, "DriverDate") {
            Val::Str(d) => {
                let p: Vec<&str> = d.split('-').collect();
                if p.len() == 3 {
                    match (p[2].parse(), p[0].parse(), p[1].parse()) {
                        (Ok(y), Ok(m), Ok(dd)) => Some((y, m, dd)),
                        _ => None,
                    }
                } else {
                    None
                }
            }
            _ => None,
        };
        if !out.iter().any(|d: &Driver| d.gpu == desc) {
            out.push(Driver { gpu: desc, version, date });
        }
    }
    out
}

// ---------------- page file ----------------

/// false = the page file was switched off completely (Unreal Engine games can crash)
pub fn pagefile_on() -> bool {
    match reg::read(Root::HKLM, r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management", "PagingFiles") {
        // REG_MULTI_SZ arrives as raw bytes (UTF-16)
        Val::Bin(b) => {
            let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            String::from_utf16_lossy(&u).chars().any(|c| c.is_alphanumeric())
        }
        Val::Str(s) => !s.trim().is_empty(),
        _ => true, // unknown: don't raise a false alarm
    }
}

// ---------------- code integrity (Memory Integrity, driver signing, kernel debugger) ----------------

pub struct CodeIntegrity {
    /// Memory Integrity (HVCI) is actually running right now
    pub hvci: bool,
    /// test signing mode = driver signature enforcement weakened
    pub test_signing: bool,
}

type NtQsi = unsafe extern "system" fn(u32, *mut c_void, u32, *mut u32) -> i32;

fn ntqsi() -> Option<NtQsi> {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    unsafe {
        let n: Vec<u16> = "ntdll.dll\0".encode_utf16().collect();
        let h = GetModuleHandleW(n.as_ptr());
        if h.is_null() {
            return None;
        }
        let f = GetProcAddress(h, c"NtQuerySystemInformation".as_ptr().cast())?;
        Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, NtQsi>(f))
    }
}

// ---------------- why Memory Integrity may not start (read only, nothing is changed) ----------------

/// Windows' hypervisor is running (CPUID leaf 1, ECX bit 31). Memory Integrity needs it.
pub fn hypervisor_present() -> bool {
    #[allow(unused_unsafe)]
    let r = unsafe { std::arch::x86_64::__cpuid(1) };
    r.ecx & (1 << 31) != 0
}

/// Virtualization is switched on in the BIOS / UEFI (AMD SVM Mode, Intel VT-x).
/// Only meaningful while Windows' hypervisor is not running.
pub fn virtualization_in_firmware() -> bool {
    // PF_VIRT_FIRMWARE_ENABLED
    unsafe { windows_sys::Win32::System::Threading::IsProcessorFeaturePresent(21) != 0 }
}

/// Reads the boot setting "hypervisorlaunchtype" of the running Windows (bcdedit, read only).
/// Some(true) = Off (Memory Integrity can't start), Some(false) = Auto or not set (Windows default).
pub fn hypervisor_launch_off() -> Option<bool> {
    let o = crate::run::run("bcdedit.exe", &["/enum", "{current}"], 15).ok()?;
    if !o.ok {
        return None;
    }
    for line in o.stdout.lines() {
        let mut it = line.split_whitespace();
        if it.next().is_some_and(|k| k.eq_ignore_ascii_case("hypervisorlaunchtype")) {
            return Some(it.next().is_some_and(|v| v.eq_ignore_ascii_case("off")));
        }
    }
    // the element names are the same in every Windows language; a missing line means the default (Auto)
    o.stdout.to_lowercase().contains("{current}").then_some(false)
}

/// SystemCodeIntegrityInformation (class 103): the same source Windows itself uses.
pub fn code_integrity() -> Option<CodeIntegrity> {
    let f = ntqsi()?;
    #[repr(C)]
    struct Ci {
        len: u32,
        options: u32,
    }
    let mut ci = Ci { len: 8, options: 0 };
    let mut ret = 0u32;
    let st = unsafe { f(103, &mut ci as *mut Ci as *mut c_void, 8, &mut ret) };
    if st < 0 {
        return None;
    }
    Some(CodeIntegrity {
        hvci: ci.options & 0x400 != 0,        // CODEINTEGRITY_OPTION_HVCI_KMCI_ENABLED
        test_signing: ci.options & 0x02 != 0, // CODEINTEGRITY_OPTION_TESTSIGN
    })
}

/// SystemKernelDebuggerInformation (class 35)
pub fn kernel_debugger_on() -> Option<bool> {
    let f = ntqsi()?;
    let mut info = [0u8; 2]; // KernelDebuggerEnabled, KernelDebuggerNotPresent
    let mut ret = 0u32;
    let st = unsafe { f(35, info.as_mut_ptr() as *mut c_void, 2, &mut ret) };
    if st < 0 { None } else { Some(info[0] != 0) }
}

// ---------------- RAM ----------------

/// installed RAM in GB as Windows sees it
pub fn ram_gb() -> f64 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    unsafe {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut m) == 0 {
            return 0.0;
        }
        m.ullTotalPhys as f64 / 1024f64.powi(3)
    }
}

/// Some(false) = laptop on battery, Some(true) = plugged in, None = desktop / unknown
pub fn on_ac_power() -> Option<bool> {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    unsafe {
        let mut st: SYSTEM_POWER_STATUS = std::mem::zeroed();
        if GetSystemPowerStatus(&mut st) == 0 || st.BatteryFlag == 128 || st.BatteryFlag == 255 {
            return None;
        }
        match st.ACLineStatus {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}

/// Windows is waiting for a restart (updates installed but not finished)
pub fn restart_pending() -> bool {
    // the Overview draws this every frame: ask the registry at most every 5 s
    static CACHE: std::sync::Mutex<Option<(std::time::Instant, bool)>> = std::sync::Mutex::new(None);
    let mut c = CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((t, v)) = *c {
        if t.elapsed() < std::time::Duration::from_secs(5) {
            return v;
        }
    }
    let v = reg::key_exists(Root::HKLM, r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired")
        || reg::key_exists(Root::HKLM, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending");
    *c = Some((std::time::Instant::now(), v));
    v
}

/// % of RAM in use right now
pub fn memory_load() -> u32 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    unsafe {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut m) == 0 { 0 } else { m.dwMemoryLoad }
    }
}

/// total CPU load in % over ~1.5 s (run in the background)
pub fn cpu_load() -> Option<f64> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetSystemTimes;
    fn v(f: &FILETIME) -> u64 {
        ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64
    }
    unsafe {
        let (mut i1, mut k1, mut u1) = (std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        if GetSystemTimes(&mut i1, &mut k1, &mut u1) == 0 {
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let (mut i2, mut k2, mut u2) = (std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        if GetSystemTimes(&mut i2, &mut k2, &mut u2) == 0 {
            return None;
        }
        let idle = v(&i2) - v(&i1);
        let total = (v(&k2) - v(&k1)) + (v(&u2) - v(&u1)); // kernel time includes idle
        if total == 0 { None } else { Some((1.0 - idle as f64 / total as f64) * 100.0) }
    }
}

/// Apps using the most RAM, grouped by name (Chrome with 20 processes = one entry).
/// Reads the system's process list only; no process is opened or touched.
const SKIP_APPS: &[&str] = &[
        "system", "idle", "registry", "memory compression", "secure system", "svchost", "csrss", "dwm", "explorer", "lsass", "services",
        "wininit", "winlogon", "smss", "fontdrvhost", "sihost", "msmpeng", "nissrv", "searchhost", "startmenuexperiencehost", "shellexperiencehost",
        "runtimebroker", "textinputhost", "ctfmon", "audiodg", "floppaboost", "powershell", "conhost", "taskhostw", "dllhost", "wudfhost", "spoolsv",
        "securityhealthservice", "smartscreen", "lockapp", "applicationframehost", "systemsettings", "mpdefendercoreservice",
];

fn skip_app(n: &str) -> bool {
    let low = n.to_lowercase();
    SKIP_APPS.contains(&low.as_str()) || low.starts_with("discovery") || low.starts_with("easyanticheat") || low.starts_with("elytra")
}

/// Apps using the graphics card right now (browser video, wallpaper apps, streams).
/// Uses the GPU Engine performance data through WMI (class names are not translated, works on German Windows).
/// Reads system data only; no process is opened or touched.
pub fn gpu_apps() -> Vec<(String, u32)> {
    let script = "$c='Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine'; $null = Get-CimInstance $c -ErrorAction Stop; Start-Sleep -Milliseconds 1000; \
        Get-CimInstance $c -ErrorAction Stop | Where-Object { $_.UtilizationPercentage -gt 0 -and $_.Name -match 'pid_(\\d+)_' } | \
        ForEach-Object { $null = $_.Name -match 'pid_(\\d+)_'; [pscustomobject]@{ P = [int]$matches[1]; U = [int]$_.UtilizationPercentage } } | Group-Object P | \
        ForEach-Object { $p = Get-Process -Id ([int]$_.Name) -ErrorAction SilentlyContinue; if ($p) { $p.ProcessName + '|' + ($_.Group | Measure-Object U -Sum).Sum } }";
    let out = match crate::run::ps(script, 20) {
        Ok(o) => o.stdout,
        Err(_) => return vec![],
    };
    let mut map: std::collections::BTreeMap<String, u32> = Default::default();
    for l in out.lines() {
        if let Some((n, u)) = l.trim().rsplit_once('|') {
            if skip_app(n) {
                continue;
            }
            if let Ok(u) = u.trim().parse::<u32>() {
                *map.entry(n.to_string()).or_default() += u;
            }
        }
    }
    let mut v: Vec<(String, u32)> = map.into_iter().map(|(n, u)| (n, u.min(100))).filter(|(_, u)| *u >= 3).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    v.truncate(6);
    v
}

/// NVIDIA only: PCIe lanes the graphics card runs with vs what it supports (nvidia-smi ships with the driver).
pub fn nvidia_pcie() -> Option<(String, u32, u32)> {
    let o = crate::run::run("nvidia-smi", &["--query-gpu=name,pcie.link.width.current,pcie.link.width.max", "--format=csv,noheader,nounits"], 10).ok()?;
    if !o.ok {
        return None;
    }
    let line = o.stdout.lines().next()?.to_string();
    let p: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
    if p.len() != 3 {
        return None;
    }
    Some((p[0].to_string(), p[1].parse().ok()?, p[2].parse().ok()?))
}

/// Desktop PC whose main monitor is driven by the processor's built-in graphics while a graphics card is installed
/// (monitor cable in the motherboard instead of the graphics card). Returns (adapter driving the monitor, graphics card).
pub fn monitor_on_igpu() -> Option<(String, String)> {
    use windows_sys::Win32::Graphics::Gdi::*;
    if on_ac_power().is_some() {
        return None; // laptops route the picture through the built-in graphics on purpose
    }
    let mut primary = None;
    unsafe {
        for i in 0..16 {
            let mut d: DISPLAY_DEVICEW = std::mem::zeroed();
            d.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
            if EnumDisplayDevicesW(std::ptr::null(), i, &mut d, 0) == 0 {
                break;
            }
            if d.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE != 0 {
                let n = d.DeviceString.iter().position(|c| *c == 0).unwrap_or(d.DeviceString.len());
                primary = Some(String::from_utf16_lossy(&d.DeviceString[..n]));
            }
        }
    }
    let primary = primary?;
    if !is_integrated(&primary) {
        return None;
    }
    let card = gpu_drivers().into_iter().map(|d| d.gpu).find(|g| is_discrete(g))?;
    Some((primary, card))
}

fn is_integrated(n: &str) -> bool {
    let l = n.to_lowercase();
    l.contains("uhd graphics") || l.contains("hd graphics") || l.contains("iris") || l == "intel(r) arc(tm) graphics" || (l.contains("radeon") && l.contains("graphics") && !l.contains(" rx") && !l.contains("pro "))
}

fn is_discrete(n: &str) -> bool {
    let l = n.to_lowercase();
    l.contains("geforce") || l.contains("nvidia rtx") || l.contains("radeon rx") || l.contains("arc(tm) a") || l.contains("arc(tm) b")
}

/// How many of THE FINALS' big files are NTFS-compressed ("Compress this drive" / folder compression).
/// Compressed game files have to be unpacked by the CPU while the game streams the map. Read-only.
pub fn game_files_compressed(game: &std::path::Path) -> (usize, usize) {
    use std::os::windows::fs::MetadataExt;
    const COMPRESSED: u32 = 0x800;
    let mut files: Vec<std::path::PathBuf> = vec![game.join("Discovery.exe"), game.join("Discovery").join("Binaries").join("Win64").join("Discovery-d.exe")];
    if let Ok(rd) = std::fs::read_dir(game.join("Discovery").join("Content").join("Paks")) {
        files.extend(rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "pak" || x == "ucas" || x == "utoc")).take(40));
    }
    let mut checked = 0;
    let mut comp = 0;
    for f in files {
        if let Ok(m) = std::fs::symlink_metadata(&f) {
            checked += 1;
            if m.file_attributes() & COMPRESSED != 0 {
                comp += 1;
            }
        }
    }
    (comp, checked)
}

/// Removes NTFS compression from every file in the game folder (compact /u), like unticking
/// "Compress contents" in the folder's properties. Refuses while the game runs. Takes minutes.
pub fn decompress_game(game: &std::path::Path) -> Result<(), String> {
    if finals_running() {
        return Err("close THE FINALS first".into());
    }
    let dir = game.to_string_lossy().replace('\'', "''");
    let o = crate::run::ps(&format!("Set-Location -LiteralPath '{dir}' -ErrorAction Stop; compact.exe /u /s /a /i /q *.* | Out-Null; if ($LASTEXITCODE -gt 1) {{ 'exit ' + $LASTEXITCODE }}"), 3600)?;
    if o.ok && o.stdout.trim().is_empty() && o.stderr.is_empty() {
        Ok(())
    } else {
        Err(format!("compact.exe could not unpack every file ({})", o.stdout.trim()))
    }
}

pub fn heavy_apps() -> Vec<(String, u64)> {
    let script = "Get-Process | Group-Object ProcessName | ForEach-Object { $_.Name + '|' + [int](($_.Group | Measure-Object WorkingSet64 -Sum).Sum / 1MB) }";
    let out = crate::run::ps(script, 20);
    let mut v: Vec<(String, u64)> = match out {
        Ok(o) => o
            .stdout
            .lines()
            .filter_map(|l| {
                let (n, mb) = l.trim().rsplit_once('|')?;
                if skip_app(n) {
                    return None;
                }
                Some((n.to_string(), mb.trim().parse().ok()?))
            })
            .filter(|(_, mb)| *mb >= 300)
            .collect(),
        Err(_) => vec![],
    };
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    v.truncate(6);
    v
}

/// Closes an app the normal way (like clicking X), so it can save. Never used on Windows parts or the game.
pub fn close_app(name: &str) -> Result<(), String> {
    let low = name.to_lowercase();
    if low.starts_with("discovery") || low.starts_with("easyanticheat") || low.starts_with("elytra") {
        return Err("the game and its anti-cheat are never touched".into());
    }
    let o = crate::run::run("taskkill", &["/IM", &format!("{name}.exe")], 15)?;
    if o.ok {
        Ok(())
    } else {
        Err(format!("{name} didn't close (it may need you to confirm in its own window, or run elevated)"))
    }
}

/// Empties the standby list (cached files Windows keeps in RAM), like Microsoft RAMMap's "Empty Standby List".
/// Windows refills it as needed; nothing is lost. Returns the RAM % before and after.
pub fn free_standby() -> Result<(u32, u32), String> {
    use windows_sys::Win32::Foundation::{CloseHandle, LUID};
    use windows_sys::Win32::Security::{AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    let before = memory_load();
    unsafe {
        // SeProfileSingleProcessPrivilege is needed for memory list commands
        let mut tok = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut tok) == 0 {
            return Err("could not get admin rights for this".into());
        }
        let name: Vec<u16> = "SeProfileSingleProcessPrivilege\0".encode_utf16().collect();
        let mut luid: LUID = std::mem::zeroed();
        LookupPrivilegeValueW(std::ptr::null(), name.as_ptr(), &mut luid);
        let tp = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }] };
        AdjustTokenPrivileges(tok, 0, &tp, 0, std::ptr::null_mut(), std::ptr::null_mut());
        CloseHandle(tok);
        let f = ntset().ok_or("Windows function not found")?;
        let mut cmd: u32 = 4; // MemoryPurgeStandbyList
        let st = f(80, &mut cmd as *mut u32 as *mut c_void, 4); // SystemMemoryListInformation
        if st < 0 {
            return Err(format!("Windows refused (status {st:#x})"));
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(300));
    Ok((before, memory_load()))
}

type NtSsi = unsafe extern "system" fn(u32, *mut c_void, u32) -> i32;

fn ntset() -> Option<NtSsi> {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    unsafe {
        let n: Vec<u16> = "ntdll.dll\0".encode_utf16().collect();
        let h = GetModuleHandleW(n.as_ptr());
        if h.is_null() {
            return None;
        }
        GetProcAddress(h, c"NtSetSystemInformation".as_ptr().cast()).map(|f| std::mem::transmute::<unsafe extern "system" fn() -> isize, NtSsi>(f))
    }
}

#[cfg(test)]
mod lane_tests {
    use super::pcie_from_lanes;
    fn l(n: &str, i: u32, v: &str, c: u32, m: u32) -> (String, u32, String, Option<u32>, Option<u32>) {
        (n.into(), i, v.into(), Some(c), Some(m))
    }
    #[test]
    fn amd_internal_switch_uses_upstream_port() {
        // GPU reports internal x16, upstream port is the real slot link (x8 of x16), AMD CPU root port ignored
        let v = vec![l("RX", 0, "1002", 16, 16), l("RX", 1, "1002", 16, 16), l("RX", 2, "1002", 8, 16), l("RX", 3, "1022", 8, 16)];
        assert_eq!(pcie_from_lanes(&v), Some(("RX".into(), 8, 16)));
    }
    #[test]
    fn x8_card_in_x16_slot_is_fine() {
        let v = vec![l("RX 7600 XT", 0, "1002", 16, 16), l("RX 7600 XT", 1, "1002", 16, 16), l("RX 7600 XT", 2, "1002", 8, 8), l("RX 7600 XT", 3, "1022", 8, 16)];
        assert_eq!(pcie_from_lanes(&v), Some(("RX 7600 XT".into(), 8, 8)));
    }
    #[test]
    fn nvidia_direct() {
        let v = vec![l("RTX", 0, "10DE", 16, 16), l("RTX", 1, "1022", 16, 16)];
        assert_eq!(pcie_from_lanes(&v), Some(("RTX".into(), 16, 16)));
    }
}


/// THE FINALS (Discovery*.exe) or its anti-cheat is running right now (process list only)
pub fn finals_running() -> bool {
    let Ok(o) = crate::run::run("tasklist", &["/fo", "csv", "/nh"], 10) else { return false };
    o.stdout.lines().filter_map(|l| l.split(',').next()).map(|n| n.trim_matches('"').to_lowercase()).any(|n| n.starts_with("discovery"))
}

/// Embark's stutter fix: delete the graphics driver's shader caches and the DirectX Shader Cache.
/// Files in use are skipped; links/junctions are never followed. Returns (bytes deleted, files skipped).
pub fn clear_shader_caches() -> Result<(u64, u64), String> {
    if finals_running() {
        return Err("close THE FINALS first".into());
    }
    let local = std::env::var("LOCALAPPDATA").map_err(|_| "LOCALAPPDATA not set".to_string())?;
    let profile = std::env::var("USERPROFILE").unwrap_or_default();
    let mut dirs: Vec<std::path::PathBuf> = vec![
        std::path::Path::new(&local).join(r"AMD\DxCache"),
        std::path::Path::new(&local).join(r"AMD\DxcCache"),
        std::path::Path::new(&local).join(r"NVIDIA\DXCache"),
        std::path::Path::new(&local).join(r"Intel\ShaderCache"),
        std::path::Path::new(&local).join("D3DSCache"),
    ];
    if !profile.is_empty() {
        dirs.push(std::path::Path::new(&profile).join(r"AppData\LocalLow\AMD\DxCache"));
    }
    let (mut freed, mut skipped) = (0u64, 0u64);
    fn walk(dir: &std::path::Path, freed: &mut u64, skipped: &mut u64) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
            if m.file_type().is_symlink() {
                continue;
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if m.file_attributes() & 0x400 != 0 {
                    continue; // reparse point (junction): never follow
                }
            }
            if m.is_dir() {
                walk(&p, freed, skipped);
                let _ = std::fs::remove_dir(&p); // only succeeds when empty
            } else if std::fs::remove_file(&p).is_ok() {
                *freed += m.len();
            } else {
                *skipped += 1;
            }
        }
    }
    for d in dirs {
        if d.is_dir() {
            walk(&d, &mut freed, &mut skipped);
        }
    }
    Ok((freed, skipped))
}
