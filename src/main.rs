#![windows_subsystem = "windows"]
//! Floppa Boost - safe, reversible Windows 11 gaming tweaks, tuned for THE FINALS.

mod adlx;
mod apps;
mod checks;
mod clean;
mod clip;
mod reg;
mod run;
mod startup;
mod tweaks;
mod update;
mod ui;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// shown once after the app updated itself
pub const WHATS_NEW: &str = "fixed: boosts whose tasks don't exist on your PC (like Office telemetry without Office) now show as not available instead of staying on Can be optimized. Network adapter boosts reconnect your internet for a few seconds, so they now wait for your next restart by default (switch: Apply network boosts right away). New optional boosts: Diagnostic Policy Service off, GPU energy meter off, DNS asks one network at a time, menus open without delay.";

fn main() -> eframe::Result<()> {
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
