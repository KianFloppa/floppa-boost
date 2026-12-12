//! Runs Windows tools (powercfg, PowerShell, sc, fsutil...) with a time limit, so a tool that
//! hangs (it happens, e.g. network adapter queries) can never freeze a check or "Apply recommended".

use std::io::Read;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

pub struct Out {
    pub stdout: String,
    pub stderr: String,
    pub ok: bool,
}

pub fn run(program: &str, args: &[&str], secs: u64) -> Result<Out, String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(0x0800_0000) // no console window
        .spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    // read both pipes on their own threads so a full pipe can't block the tool
    let mut so = child.stdout.take().unwrap();
    let mut se = child.stderr.take().unwrap();
    let t1 = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = so.read_to_end(&mut b);
        b
    });
    let t2 = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = se.read_to_end(&mut b);
        b
    });
    // wait on the process handle itself: returns the moment the tool exits (no polling delay)
    let waited = unsafe {
        use std::os::windows::io::AsRawHandle;
        windows_sys::Win32::System::Threading::WaitForSingleObject(child.as_raw_handle() as _, (secs.min(4_000_000) * 1000) as u32)
    };
    if waited != 0 {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("{program} took longer than {secs} s and was stopped"));
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&t1.join().unwrap_or_default()).to_string();
    let stderr = String::from_utf8_lossy(&t2.join().unwrap_or_default()).trim().to_string();
    Ok(Out { stdout, stderr, ok: status.success() })
}

/// PowerShell with a time limit
pub fn ps(cmd: &str, secs: u64) -> Result<Out, String> {
    run("powershell", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", cmd], secs)
}
