#![windows_subsystem = "windows"]
//! Floppa Boost - safe, reversible Windows 11 gaming tweaks, tuned for THE FINALS.

mod checks;
mod clean;
mod clip;
mod reg;
mod startup;
mod tweaks;
mod ui;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> eframe::Result<()> {
    unsafe {
        windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // one copy at a time
        use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows_sys::Win32::System::Threading::CreateMutexW;
        let name: Vec<u16> = "Local\\FloppaBoostSingleInstance\0".encode_utf16().collect();
        let _m = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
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
