# Working on Floppa Boost

Everything a new contributor (or a new chat session) needs to continue the project without the earlier conversation.

## What it is

A Windows 11 tweak app in Rust (egui) tuned for THE FINALS. Every boost is a switch: it shows whether the setting was already optimized before the app touched it, saves the old value before changing anything (`%APPDATA%\FloppaBoost\backup.json`), and switching it off puts the exact old value back. Downloads and self-updates come from https://floppaboost.pages.dev.

## Layout

| Path | What it is |
|---|---|
| `src/tweaks.rs` | Every boost (`all()`), status checks, apply / revert with backup, restart bookkeeping, restore point |
| `src/ui.rs` | The interface: Overview, Boost, Clean up, THE FINALS, Startup apps tabs |
| `src/checks.rs` | Read-only PC checks (refresh rate, disks, HAGS state, code integrity, virtualization, shader cache reset, game file unpacking) |
| `src/startup.rs` | Startup apps (Run keys, Startup folders, Store app startup tasks), program services, program scheduled tasks |
| `src/clean.rs` | Clean up tab |
| `src/update.rs` | Self-update (version.json, SHA-256 check, swap and restart) |
| `src/adlx.rs` | Restore-only helper: puts back AMD driver values that 0.56.0 changed. Never extend it (see rules) |
| `src/run.rs`, `src/reg.rs` | Running Windows tools with a time limit; registry access |
| `updates/` | The website and update files, served by Cloudflare Pages (project `floppaboost`, built from this folder on every push to `main`) |
| `research/RESEARCH.md` | Every boost's sources, and every idea that was checked and rejected, with the reason |
| `README.md` | User-facing overview and the full technical changelog |

## Build

The project cross-compiles from Linux (`.cargo/config.toml` sets the target):

```
rustup target add x86_64-pc-windows-gnu
apt install gcc-mingw-w64-x86-64
cargo build --release   # target/x86_64-pc-windows-gnu/release/FloppaBoost.exe
```

`cargo test` does not run on Linux (winit). Logic is tested with small standalone copies: `rustc --edition 2021 --test file.rs`. Wine in the build environment crashed on start, so nothing has been run on real Windows except by the owner and their friends; treat every new boost as untested until they report back.

## Releasing

1. Bump `version` in `Cargo.toml`, set `WHATS_NEW` in `src/main.rs` (shown once after the app updates).
2. Add the technical entry to the README changelog and the sources to `research/RESEARCH.md`.
3. `./release.sh "plain-language patch note"`. It builds, copies the exe to `updates/`, writes `version.json` (version, SHA-256, notes, date), adds the note to `updates/changelog.json` (the website's patch notes) and updates the version, date and boost count on the website.
4. Commit and push to `main`. About 90 seconds later Cloudflare has deployed it; check `https://floppaboost.pages.dev/version.json` and the SHA-256 of the live exe. Every installed copy updates itself within 30 minutes.

**The owner approves every release.** Prepare new boosts on a branch, show the list, and only release after a clear yes.

## Rules set by the owner

- Only real settings switches. No info-only checks or benchmark features as new additions, no driver update advice (drivers are up to date).
- Never touch AMD graphics drivers or their settings, by any route (registry, ADLX, AMD Software). Never change the BIOS; information about BIOS settings is fine.
- No custom presets or one-click bundles of optional boosts. "Optimize the rest" applies the recommended boosts only.
- Nothing that conflicts with THE FINALS' anti-cheat: Memory Integrity, Secure Boot and driver signing stay on, no bcdedit / timer / HPET tweaks, nothing that touches the game process, no NVIDIA Profile Inspector style driver profiles.
- Security stays on: Windows Update, Defender real-time protection, SmartScreen, CPU vulnerability mitigations, no hosts-file blocking.
- Only performance settings. Comfort changes (for example audio volume during calls) don't belong in the app.
- No emoji or symbol glyphs in the app or website UI; text labels only.
- Research goes into `research/RESEARCH.md` with dates and sources before a boost ships. Be honest about what a boost does; don't promise FPS numbers.
- Floppa Crosshair is a separate app and is never bundled.
- Patreon: https://patreon.com/kianfloppa

## Adding a boost

Add a `Tweak` to `all()` in `src/tweaks.rs` (id, name, plain description with the trade-off, category, impact, restart, recommended, kind). Most boosts are `Kind::Reg` (registry values with the value that counts as "on", the Windows default and the value assumed when missing), `Kind::TasksOff`, `Kind::ServiceOff`, power settings or adapter properties. Rules the code relies on:

- No two boosts write the same registry value, power setting, service or task.
- Boosts that share a backup list (scheduled tasks) need their own `is_*_task` matcher in `Backup::has`.
- Adapter, device and task boosts go through `apply_each`, so an item that Windows refuses is remembered and skipped instead of blocking the boost.
- Registry keys that Windows protects from administrators (Windows Search, audio endpoint FxProperties) can't be written; check that a key is writable before building on it.
- A boost that is withdrawn gets a one-time restore in `Backup::restore_retired`.

## Open items

- Waiting for real-Windows confirmation: restart tracking and the Memory Integrity diagnosis (0.59.0), the Store app and program task sections of the Startup apps tab, the four boosts from 0.62.0.
- The owner hasn't decided whether "Graphics power settings at maximum" (an AMD power-plan entry), "Windows doesn't swap your graphics driver" and the shader cache button count as touching AMD drivers.
- Branch `next-round` on GitHub is merged into `main` and can be deleted.
