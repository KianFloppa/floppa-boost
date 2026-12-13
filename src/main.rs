#![windows_subsystem = "windows"]
//! Floppa Boost - safe, reversible Windows 11 gaming tweaks, tuned for THE FINALS.

mod adlx;
mod apps;
mod checks;
mod crashes;
mod clean;
mod clip;
mod finals_settings;
mod reg;
mod run;
mod steam;
mod startup;
mod tweaks;
mod update;
mod ui;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// shown once after the app updated itself
pub const WHATS_NEW: &str = "Floppa Boost 1.0: built in the open by GitHub Actions, safer backups (a damaged backup file is never overwritten), error reports saved to crash.log, a sturdier updater, and up-to-date texts.";

/// An unexpected error used to close the app without a word (no console window). Now it is written to
/// %APPDATA%\FloppaBoost\crash.log with the version, so it can be reported, and if the window itself
/// is affected the user gets a short message. Backups are saved after every change, so nothing is lost.
fn crash_log() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current().name().unwrap_or("worker").to_string();
        let line = format!(
            "{} Floppa Boost {VERSION} ({thread}): {info}\n",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
        );
        let dir = std::env::var_os("APPDATA").map(std::path::PathBuf::from).unwrap_or_else(|| ".".into()).join("FloppaBoost");
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("crash.log")) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
        if thread == "main" {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
            let text: Vec<u16> = "Floppa Boost ran into an error and has to close. Your backups are safe.\n\nThe details were saved to %APPDATA%\\FloppaBoost\\crash.log. Please send that file with a bug report.\0".encode_utf16().collect();
            let title: Vec<u16> = "Floppa Boost\0".encode_utf16().collect();
            unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR) };
        }
        default(info);
    }));
}

fn main() -> eframe::Result<()> {
    crash_log();
    // helper mode, only used to put back an AMD driver value that 0.56.0 changed (see adlx.rs)
    {
        let args: Vec<String> = std::env::args().collect();
        if args.iter().any(|a| a == "--apply-network") {
            std::process::exit(tweaks::run_network_queue());
        }
        if let Some(i) = args.iter().position(|a| a == "--adlx") {
            std::process::exit(adlx::run(&args[i + 1..]));
        }
    }
    unsafe {
        windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // one copy at a time
        use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows_sys::Win32::System::Threading::CreateMutexW;
        let name: Vec<u16> = "Local\\FloppaBoostSingleInstance\0".encode_utf16().collect();
        // right after an update the old copy may still be closing: wait for it (max 10 s)
        let after_update = std::env::args().any(|a| a == "--after-update");
        let mut tries = if after_update { 40 } else { 0 };
        let _m = loop {
            let m = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            if GetLastError() != ERROR_ALREADY_EXISTS || tries == 0 {
                break m;
            }
            windows_sys::Win32::Foundation::CloseHandle(m);
            tries -= 1;
            std::thread::sleep(std::time::Duration::from_millis(250));
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE};
            let title: Vec<u16> = format!("Floppa Boost v{VERSION}\0").encode_utf16().collect();
            let w = FindWindowW(std::ptr::null(), title.as_ptr());
            if !w.is_null() {
                ShowWindow(w, SW_RESTORE);
                SetForegroundWindow(w);
            }
            return Ok(());
        }
    }
    std::thread::spawn(update::cleanup_old);
    let icon = include_bytes!("../assets/icon256.rgba");
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(format!("Floppa Boost v{VERSION}"))
            .with_inner_size([900.0, 720.0])
            .with_min_inner_size([700.0, 500.0])
            .with_icon(eframe::egui::IconData { rgba: icon.to_vec(), width: 256, height: 256 }),
        ..Default::default()
    };
    eframe::run_native("Floppa Boost", options, Box::new(|cc| Ok(Box::new(ui::App::new(cc)))))
}
