# Floppa Boost

Safe, reversible Windows 11 gaming tweaks in one small Rust app (`FloppaBoost.exe`), tuned for **THE FINALS**. It works like WinToys, but only keeps the tweaks that matter for FPS and latency.

## Safety rules

- **Every switch shows the real current state** and can be turned off again.
- **Your original values are backed up** to `%APPDATA%\FloppaBoost\backup.json` *before* the first change. Turning a tweak off restores exactly what you had.
- **Revert everything** restores all backed-up values with one click. **Create restore point** makes a Windows restore point first if you want an extra safety net (Windows allows one per 24 h).
- Only Windows settings are changed: no drivers, no services, no Defender, **never the BIOS**, and nothing touches the game process.
- THE FINALS-safe: Memory Integrity, Core isolation and Secure Boot are **required** by the game's anti-cheat, so the app checks that they're **on** instead of switching them off. Details: [research/RESEARCH.md](research/RESEARCH.md).
- The app doesn't need to keep running. Apply your tweaks, close it, then play.
- It asks for administrator rights (needed for system-wide settings).

## Tabs

**Boost**

| Tweak | Impact | Restart |
|---|---|---|
| Game Mode | Medium | |
| Hardware-accelerated GPU scheduling | Medium | Yes |
| Background recording off (Game DVR) | High | |
| THE FINALS on the high-performance GPU | Medium | |
| Optimizations for windowed games (DX11 games only) | Small | |
| Ultimate Performance power plan | High | |
| Power throttling off | Small | Recommended |
| Mouse acceleration off | Small | |
| No Windows Update uploads to other PCs | Medium | |

The tab also has **Apply all recommended**, **Create restore point** and **Revert everything** buttons.

**THE FINALS**: finds the game through Steam (or takes a pasted path). It shows whether Memory Integrity and Secure Boot are on, as the anti-cheat requires, lists what was left out on purpose and why, and gives tips for game day.

**Startup apps**: turns apps that start with Windows on or off, the same way Task Manager does. Nothing is deleted.

## Important for THE FINALS

Embark's anti-cheat rules list **custom overlays** and overclocking software among tools that can be flagged. Close Floppa Crosshair and similar overlays before playing THE FINALS.

## Build

```
rustup target add x86_64-pc-windows-gnu
apt install gcc-mingw-w64-x86-64
cargo build --release   # -> target/x86_64-pc-windows-gnu/release/FloppaBoost.exe
```

## Code layout

| File | What it does |
|---|---|
| `src/tweaks.rs` | Every tweak: detect, apply (with backup), revert; power plans; requirement checks; restore point |
| `src/reg.rs` | Registry read/write/enumerate (64-bit view) |
| `src/startup.rs` | Startup apps through StartupApproved (Task Manager method) |
| `src/ui.rs` | Interface (egui 0.38) |
| `build.rs`, `assets/` | Icon, version info, administrator manifest |

## Changelog

- **0.1.0** (2026-12-10): First version.
