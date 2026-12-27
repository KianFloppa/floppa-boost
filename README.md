# Floppa Boost

Free, open-source Windows 11 app that switches off the Windows settings that cost frames, cause stutter or add input lag in **THE FINALS**. Every change is a switch: the app saves your old value first, and switching it off puts exactly that value back.

**Download: https://floppaboost.pages.dev/download/** (one file, no installer, asks before it updates itself, Windows 11 only)

**Status: complete.** Floppa Boost does everything it was made to do. Active development is done, and it's still supported: crucial bugs get fixed. [Report a bug](https://github.com/KianFloppa/floppa-boost/issues).

## What it does

- **Boosts** (154 switches, 70 recommended): power plan and CPU, GPU scheduling, Game Mode and Game Bar, network adapter latency, background services and scheduled tasks, telemetry, visual effects. Each one says what it changes, why it helps and any trade-off. Full list: https://floppaboost.pages.dev/features/
- **THE FINALS**: the game's own settings file (with a comp preset and backups), the Windows boosts that only concern the game, a shader cache reset, anti-cheat readiness checks and the game's crash reports.
- **Clean up**: temp files, update leftovers, crash dumps and logs; never shader caches, Downloads or the Recycle Bin.
- **Startup and apps**: programs that start with Windows, program services and tasks, preinstalled apps you can remove.

## Safety

- Every old value is backed up to `%APPDATA%\FloppaBoost\backup.json` before the first change. **Revert everything** puts all of them back. "Apply recommended" and "Turn on all" make a Windows restore point first (setting).
- THE FINALS' anti-cheat needs Memory Integrity, Secure Boot and driver signing: the app checks they're on and never switches them off. Nothing touches the game process, the BIOS, timers (bcdedit/HPET) or your graphics driver's settings. Windows Update, Defender's live protection, SmartScreen and the CPU security fixes stay on.
- Sources for every boost, and every idea that was checked and rejected with the reason: [research/RESEARCH.md](research/RESEARCH.md).

## Privacy

The app contacts only floppaboost.pages.dev (update check and download). No telemetry, no account, no ads. [Privacy policy](https://floppaboost.pages.dev/privacy/).

## Code signing policy

Releases are built by GitHub Actions from this repository ([build.yml](.github/workflows/build.yml)) and published as [GitHub releases](https://github.com/KianFloppa/floppa-boost/releases) with their SHA-256. Signing through the SignPath Foundation open-source program is applied for: free code signing provided by SignPath.io, certificate by SignPath Foundation. Team roles and details: [CODE_SIGNING.md](CODE_SIGNING.md).

## Uninstall

Press **Revert everything** in the app, close it, and delete `FloppaBoost.exe` and the folder `%APPDATA%\FloppaBoost`. Nothing else is installed.

## Build

```
rustup target add x86_64-pc-windows-gnu
apt install gcc-mingw-w64-x86-64
cargo build --release   # target/x86_64-pc-windows-gnu/release/FloppaBoost.exe
```

Working on the code: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md). Changes per version: [CHANGELOG.md](CHANGELOG.md).

## Support

Floppa Boost is free and open source, with no ads and no account. If it helps you, you can support the work on [Patreon](https://www.patreon.com/c/kianfloppa).

More free tools: [Floppa Crosshair](https://floppacrosshair.pages.dev) (crosshair overlay), [Floppa StreamChat](https://floppastreamchat.pages.dev) (Twitch, YouTube, Kick and TikTok chat in one window), [Floppa Chrome](https://floppachrome.pages.dev) (Chrome privacy and speed switches).

## License

MIT, see [LICENSE](LICENSE). Not affiliated with Embark Studios or Microsoft. THE FINALS is a trademark of Embark Studios AB.
