//! Runs Windows tools (powercfg, PowerShell, sc, fsutil...) with a time limit, so a tool that
//! hangs (it happens, e.g. network adapter queries) can never freeze a check or "Optimize the rest".

use std::io::Read;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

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
    let deadline = Instant::now() + Duration::from_secs(secs);
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{program} took longer than {secs} s and was stopped"));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(e.to_string()),
        }
    };
    let stdout = String::from_utf8_lossy(&t1.join().unwrap_or_default()).to_string();
    let stderr = String::from_utf8_lossy(&t2.join().unwrap_or_default()).trim().to_string();
    Ok(Out { stdout, stderr, ok: status.success() })
}

/// PowerShell with a time limit
pub fn ps(cmd: &str, secs: u64) -> Result<Out, String> {
    run("powershell", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", cmd], secs)
}
