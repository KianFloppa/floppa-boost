//! AMD graphics driver settings through AMD's official ADLX interface (amdadlx64.dll, installed with the driver).
//!
//! This code only ever runs in a short-lived helper process (`FloppaBoost.exe --adlx ...`). If the
//! driver interface is missing or misbehaves, only the helper ends and the boost shows as not available.
//!
//! The vtable slot numbers follow the C declarations in the ADLX SDK
//! (github.com/GPUOpen-LibrariesAndSDKs/ADLX, SDK/Include/ISystem.h and I3DSettings.h, SDK 2.0.0.125).
//! Only global 3D settings are read or written; nothing here touches GPU tuning (clocks, voltage, fans).

use std::ffi::c_void;
use std::mem::transmute;
use std::ptr::null_mut;

type P = *mut c_void;
const ADLX_OK: i32 = 0;
const ADLX_ALREADY_ENABLED: i32 = 1;
/// ADLX_MAKE_FULL_VER(2, 0, 0, 125)
const SDK_VERSION: u64 = (2u64 << 48) | 125;

// IADLXSystem (no IADLXInterface base)
const SYS_GET_GPUS: usize = 1;
const SYS_GET_3D_SERVICES: usize = 7;
// IADLXInterface
const RELEASE: usize = 1;
// IADLXList / IADLXGPUList
const LIST_BEGIN: usize = 5;
const LIST_END: usize = 6;
const LIST_AT_GPU: usize = 11;

/// One on/off (or mode) setting: slots in IADLX3DSettingsServices and in the setting's own interface.
struct Setting {
    name: &'static str,
    /// IADLX3DSettingsServices::Get...(gpu, &iface)
    service_slot: usize,
    /// IsSupported(bool*)
    supported_slot: usize,
    /// IsEnabled(bool*) or GetMode(int*)
    get_slot: usize,
    /// SetEnabled(bool) or SetMode(int)
    set_slot: usize,
    /// true: the value is an enum (V-Sync mode 0..3), false: a bool
    mode: bool,
}

const SETTINGS: [Setting; 5] = [
    // IADLX3DAntiLag: IsSupported 3, IsEnabled 4, SetEnabled 5
    Setting { name: "antilag", service_slot: 3, supported_slot: 3, get_slot: 4, set_slot: 5, mode: false },
    // IADLX3DChill: IsSupported 3, IsEnabled 4, GetFPSRange 5, GetMinFPS 6, GetMaxFPS 7, SetEnabled 8
    Setting { name: "chill", service_slot: 4, supported_slot: 3, get_slot: 4, set_slot: 8, mode: false },
    // IADLX3DEnhancedSync: IsSupported 3, IsEnabled 4, SetEnabled 5
    Setting { name: "esync", service_slot: 7, supported_slot: 3, get_slot: 4, set_slot: 5, mode: false },
    // IADLX3DWaitForVerticalRefresh: IsSupported 3, IsEnabled 4, GetMode 5, SetMode 6
    Setting { name: "vsync", service_slot: 8, supported_slot: 3, get_slot: 5, set_slot: 6, mode: true },
    // IADLX3DFrameRateTargetControl: IsSupported 3, IsEnabled 4, GetFPSRange 5, GetFPS 6, SetEnabled 7
    Setting { name: "frtc", service_slot: 9, supported_slot: 3, get_slot: 4, set_slot: 7, mode: false },
];

unsafe fn slot(obj: P, idx: usize) -> *const c_void {
    let vtbl = *(obj as *const *const *const c_void);
    *vtbl.add(idx)
}

unsafe fn release(obj: P) {
    if !obj.is_null() {
        let f: unsafe extern "system" fn(P) -> i32 = transmute(slot(obj, RELEASE));
        f(obj);
    }
}

/// method(this, T** out)
unsafe fn get_obj(obj: P, idx: usize) -> Option<P> {
    let f: unsafe extern "system" fn(P, *mut P) -> i32 = transmute(slot(obj, idx));
    let mut out: P = null_mut();
    (f(obj, &mut out) == ADLX_OK && !out.is_null()).then_some(out)
}

/// method(this, IADLXGPU* gpu, T** out)
unsafe fn get_obj_for_gpu(obj: P, idx: usize, gpu: P) -> Option<P> {
    let f: unsafe extern "system" fn(P, P, *mut P) -> i32 = transmute(slot(obj, idx));
    let mut out: P = null_mut();
    (f(obj, gpu, &mut out) == ADLX_OK && !out.is_null()).then_some(out)
}

unsafe fn get_bool(obj: P, idx: usize) -> Option<bool> {
    let f: unsafe extern "system" fn(P, *mut u8) -> i32 = transmute(slot(obj, idx));
    let mut v: u8 = 0;
    (f(obj, &mut v) == ADLX_OK).then_some(v != 0)
}

unsafe fn get_i32(obj: P, idx: usize) -> Option<i32> {
    let f: unsafe extern "system" fn(P, *mut i32) -> i32 = transmute(slot(obj, idx));
    let mut v: i32 = 0;
    (f(obj, &mut v) == ADLX_OK).then_some(v)
}

unsafe fn set_bool(obj: P, idx: usize, v: bool) -> i32 {
    let f: unsafe extern "system" fn(P, u8) -> i32 = transmute(slot(obj, idx));
    f(obj, v as u8)
}

unsafe fn set_i32(obj: P, idx: usize, v: i32) -> i32 {
    let f: unsafe extern "system" fn(P, i32) -> i32 = transmute(slot(obj, idx));
    f(obj, v)
}

unsafe fn list_pos(obj: P, idx: usize) -> u32 {
    let f: unsafe extern "system" fn(P) -> u32 = transmute(slot(obj, idx));
    f(obj)
}

unsafe fn list_at(list: P, i: u32) -> Option<P> {
    let f: unsafe extern "system" fn(P, u32, *mut P) -> i32 = transmute(slot(list, LIST_AT_GPU));
    let mut out: P = null_mut();
    (f(list, i, &mut out) == ADLX_OK && !out.is_null()).then_some(out)
}

struct Adlx {
    services: P,
    gpus: Vec<P>,
    gpu_list: P,
    terminate: unsafe extern "C" fn() -> i32,
}

impl Adlx {
    unsafe fn open() -> Result<Adlx, String> {
        use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
        // System32 only: never load a same-named file from the app's own folder
        let name: Vec<u16> = "amdadlx64.dll\0".encode_utf16().collect();
        let lib = LoadLibraryExW(name.as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        if lib.is_null() {
            return Err("no AMD graphics driver interface (amdadlx64.dll) on this PC".into());
        }
        let query = GetProcAddress(lib, b"ADLXQueryFullVersion\0".as_ptr());
        let init = GetProcAddress(lib, b"ADLXInitialize\0".as_ptr()).ok_or("ADLXInitialize missing")?;
        let term = GetProcAddress(lib, b"ADLXTerminate\0".as_ptr()).ok_or("ADLXTerminate missing")?;
        let init: unsafe extern "C" fn(u64, *mut P) -> i32 = transmute(init);
        let terminate: unsafe extern "C" fn() -> i32 = transmute(term);

        // ask for the driver's own interface version first, then the SDK version these slots were read from
        let mut versions = Vec::new();
        if let Some(q) = query {
            let q: unsafe extern "C" fn(*mut u64) -> i32 = transmute(q);
            let mut v: u64 = 0;
            if q(&mut v) == ADLX_OK && v != 0 {
                versions.push(v);
            }
        }
        versions.push(SDK_VERSION);
        let mut system: P = null_mut();
        let mut last = -1;
        for v in versions {
            last = init(v, &mut system);
            if last == ADLX_OK && !system.is_null() {
                break;
            }
            system = null_mut();
        }
        if system.is_null() {
            return Err(format!("the AMD driver interface did not start (code {last})"));
        }
        let Some(services) = get_obj(system, SYS_GET_3D_SERVICES) else {
            terminate();
            return Err("the AMD driver offers no 3D settings".into());
        };
        let Some(gpu_list) = get_obj(system, SYS_GET_GPUS) else {
            release(services);
            terminate();
            return Err("the AMD driver lists no graphics card".into());
        };
        let mut gpus = Vec::new();
        let (begin, end) = (list_pos(gpu_list, LIST_BEGIN), list_pos(gpu_list, LIST_END));
        for i in begin..end.min(begin.saturating_add(8)) {
            if let Some(g) = list_at(gpu_list, i) {
                gpus.push(g);
            }
        }
        Ok(Adlx { services, gpus, gpu_list, terminate })
    }

    /// (supported, value) from the first graphics card that supports the setting
    unsafe fn read(&self, s: &Setting) -> (bool, i32) {
        for &gpu in &self.gpus {
            let Some(iface) = get_obj_for_gpu(self.services, s.service_slot, gpu) else { continue };
            let supported = get_bool(iface, s.supported_slot).unwrap_or(false);
            let value = if !supported {
                None
            } else if s.mode {
                get_i32(iface, s.get_slot)
            } else {
                get_bool(iface, s.get_slot).map(|b| b as i32)
            };
            release(iface);
            if let Some(v) = value {
                return (true, v);
            }
        }
        (false, 0)
    }

    /// writes the value on every graphics card that supports the setting
    unsafe fn write(&self, s: &Setting, value: i32) -> Result<(), String> {
        let mut done = 0;
        let mut last = ADLX_OK;
        for &gpu in &self.gpus {
            let Some(iface) = get_obj_for_gpu(self.services, s.service_slot, gpu) else { continue };
            if get_bool(iface, s.supported_slot).unwrap_or(false) {
                let r = if s.mode { set_i32(iface, s.set_slot, value) } else { set_bool(iface, s.set_slot, value != 0) };
                if r == ADLX_OK || r == ADLX_ALREADY_ENABLED {
                    done += 1;
                } else {
                    last = r;
                }
            }
            release(iface);
        }
        if done > 0 {
            Ok(())
        } else if last != ADLX_OK {
            Err(format!("the AMD driver refused the change (code {last})"))
        } else {
            Err("no graphics card supports this setting".into())
        }
    }

    unsafe fn close(self) {
        for g in self.gpus {
            release(g);
        }
        release(self.gpu_list);
        release(self.services);
        (self.terminate)();
    }
}

/// Entry point of the helper process. `get` prints one `name=supported,value` line per setting,
/// `set <name> <value>` prints `ok`. Errors are printed as `error=...` with exit code 1.
pub fn run(args: &[String]) -> i32 {
    use std::io::Write;
    unsafe {
        // a crash in here must end quietly, without a Windows error dialog
        windows_sys::Win32::System::Diagnostics::Debug::SetErrorMode(0x0001 | 0x0002);
    }
    let result: Result<String, String> = unsafe {
        match args.first().map(String::as_str) {
            Some("get") => Adlx::open().map(|a| {
                let mut out = String::new();
                for s in &SETTINGS {
                    let (sup, v) = a.read(s);
                    out.push_str(&format!("{}={},{}\n", s.name, sup as u8, v));
                }
                a.close();
                out
            }),
            Some("set") => match (args.get(1).and_then(|n| SETTINGS.iter().find(|s| s.name == n)), args.get(2).and_then(|v| v.parse::<i32>().ok())) {
                (Some(s), Some(v)) if (s.mode && (0..=3).contains(&v)) || (!s.mode && (0..=1).contains(&v)) => Adlx::open().and_then(|a| {
                    let r = a.write(s, v);
                    a.close();
                    r.map(|_| "ok\n".to_string())
                }),
                _ => Err("unknown setting or value".into()),
            },
            _ => Err("usage: --adlx get | set <name> <value>".into()),
        }
    };
    let (text, code) = match result {
        Ok(t) => (t, 0),
        Err(e) => (format!("error={e}\n"), 1),
    };
    let mut o = std::io::stdout();
    let _ = o.write_all(text.as_bytes());
    let _ = o.flush();
    code
}
