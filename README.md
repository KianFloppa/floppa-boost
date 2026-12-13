# Floppa Boost

Safe, reversible Windows 11 gaming tweaks in one small Rust app (`FloppaBoost.exe`), tuned for **THE FINALS**. It works like WinToys, but only keeps the tweaks that matter for FPS and latency.

## Download and updates

**https://floppaboost.pages.dev** (Cloudflare Pages, served from this repo's `updates/` folder; the source code stays private).

On start and then every 30 minutes (or with **Check for updates**) the app checks `version.json` there. If a newer version exists, it downloads it, verifies its SHA-256, swaps the exe and restarts itself, but only when no cleanup or restore point is running. After an update it shows a short "what's new" line once. A download that doesn't match the hash is never installed, and the previous version is deleted on the next start. To publish a release: bump `version` in `Cargo.toml`, run `./release.sh "what changed"`, then commit and push. Cloudflare deploys `updates/` automatically.

## Safety rules

- **Every switch shows the real current state** and can be turned off again.
- **Your original values are backed up** to `%APPDATA%\FloppaBoost\backup.json` *before* the first change. Turning a tweak off restores exactly what you had.
- **Revert everything** restores all backed-up values with one click. **Create restore point** makes a Windows restore point first if you want an extra safety net (Windows allows one per 24 h).
- Only Windows settings are changed: no drivers, no services, no Defender, **never the BIOS**, and nothing touches the game process.
- THE FINALS-safe: Memory Integrity, Core isolation and Secure Boot are **required** by the game's anti-cheat, so the app checks that they're **on** instead of switching them off. Details: [research/RESEARCH.md](research/RESEARCH.md).
- The app doesn't need to keep running. Apply your tweaks, close it, then play.
- It asks for administrator rights (needed for system-wide settings).

## Tabs

The pages are in the side menu on the left: Overview, Boost, Clean up, Startup and apps, and a **THE FINALS** group with two pages:
- **Game info** (read only): game location, "Ready to play" (anti-cheat requirements, game found, compressed game files, game on a USB drive), the game's own crash reports (time, game version, kind of crash; Open crash folder; copy the newest one for an Embark support ticket), what is left out on purpose, good to know.
- **Game settings**: the game's settings file (GameUserSettings.ini) with your comp settings, the Windows boosts that only concern THE FINALS (same switches as the Boost tab's THE FINALS category), and the shader cache reset.

The Overview shows one line for THE FINALS (ready to play, or what to check) with a button to Game info.

**Overview** (main page): a system check of every setting Floppa Boost knows about, sorted into:
- **Already optimized before Floppa Boost**: it was already set well when Floppa Boost first scanned your PC (the date of that first scan is saved in `%APPDATA%\FloppaBoost\first_scan.json`), or you changed it yourself outside the app.
- **Optimized by Floppa Boost**: changed by the app; your old value is in the backup.
- **Can be optimized**: each has an **Optimize** button, plus **Optimize the rest** for all of them.

**Real state, no restart for nothing:** GPU scheduling is asked directly from the graphics driver, not guessed from the registry. Anything already active is never switched on again. A setting that's already switched on but needs a restart shows as **Waiting for restart**, so you never apply it twice or restart for nothing. "Apply recommended" and "Turn on all" only touch settings that are really off. A GPU that can't do hardware scheduling shows **Not available on this PC**.

**PC checks (read only):** free space on the Windows drive and the THE FINALS drive (OK at 50 GB and 15 % free), SSD or HDD, monitor running at its highest refresh rate, GPU driver age, and whether the page file is on.

It also shows a progress bar, your Windows version, THE FINALS readiness (Memory Integrity, Secure Boot, game found) and how many apps start with Windows. The checks follow Windows' real defaults, so a missing registry value counts as whatever Windows actually does. For example, Game Mode is on by default, and Windows Update sharing defaults to local network only, which doesn't use your internet upload. A power plan that keeps the CPU at 100 % (High or Ultimate Performance) counts as optimized.

**Boost**

| Tweak | Impact | Restart |
|---|---|---|
| Game Mode | Medium | |
| Hardware-accelerated GPU scheduling | Medium | Yes |
| Game Bar recording off (Game DVR) | Medium | |
| THE FINALS on the high-performance GPU | Medium | |
| Optimizations for windowed games (DX11 games only) | Small | |
| Widgets off | Medium | |
| Defender scans use less CPU (low priority, 30 % average) | Medium | |
| Processor scheduling: Programs (Windows default, fixed only if changed) | Medium | |
| Edge doesn't run in the background (Startup boost / background mode off) | Medium | |
| Store apps can't run in the background (optional) | Small | |
| Ultimate Performance power plan | High | |
| Windows power mode: Best performance | Medium | |
| CPU boost mode: Aggressive | Medium | |
| CPU energy preference: Performance | Medium | |
| CPU core parking off (skipped on dual-chiplet X3D) | Small | |
| Power throttling off | Small | Recommended |
| USB selective suspend off (plugged in) | Small | |
| PCI Express power saving off (plugged in) | Small | |
| Mouse acceleration off | Small | |
| Sticky Keys / Filter Keys pop-up off | Medium | |
| Hibernation off, frees disk space (optional, desktops) | Medium | |
| Storage Sense on (optional) | Small | |
| **Telemetry, ads and tracking** | | |
| Diagnostic data: lowest level (AllowTelemetry 0, feedback notifications, CEIP, app telemetry) | Small | |
| Telemetry service off (DiagTrack) | Medium | |
| Telemetry scheduled tasks off (Compatibility Appraiser, CEIP, Autochk proxy, SIUF, WER queue) | Medium | |
| Ads, suggestions and auto-installed apps off | Medium | |
| Advertising ID and tailored experiences off | Small | |
| Typing, inking data and feedback prompts off | Small | |
| Activity history off | Small | |
| Recall and Click to Do off (Windows AI policies) | Medium | |
| Bing web results in Start search off (optional) | Small | |
| Windows animations off (optional) | Small | |
| Transparency effects off (optional) | Small | |
| No Windows Update uploads to other PCs | Medium | |
| Network adapter never switched off to save power | Medium | |
| Energy-Efficient Ethernet / Green Ethernet off (wired) | Small | |
| Wi-Fi power saving off (plugged in) | Small | |
| SSD TRIM on | Medium | |
| THE FINALS: above-normal CPU priority (optional) | Small | |
| THE FINALS + Easy Anti-Cheat excluded from Defender scans (Embark's recommendation) | Medium | |

The tab also has **Apply all recommended**, **Create restore point** and **Revert everything** buttons.

**THE FINALS**: finds the game through Steam (or takes a pasted path). It shows whether Memory Integrity and Secure Boot are on, as the anti-cheat requires, and lists what was left out on purpose and why.

**Clean up**: measures and deletes junk that Windows itself would also throw away:
- your and Windows' temp files older than 1 day
- old Windows Update files, removed with Microsoft's DISM component cleanup (recent updates stay uninstallable)
- the Delivery Optimization cache, cleared with Microsoft's own command
- error reports, CBS logs older than 7 days, and the thumbnail cache
- optional, off by default: crash dumps

Files in use are skipped, links and junctions are never followed, and a confirm step comes first. It never touches shader caches (deleting them causes game stutter), the Recycle Bin, Downloads, Windows.old or Prefetch.

**Startup apps**: turns apps that start with Windows on or off, the same way Task Manager does. Nothing is deleted.

## Important for THE FINALS

Embark's anti-cheat rules list **custom overlays** and overclocking software among tools that can be flagged. Close those before playing THE FINALS.

## Working on it

See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md): layout, build, release steps, the project rules and open items.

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

### 0.90.0 (2026-12-13)
- Cleaner, easier to read UI, no performance cost:
  - Bigger text throughout (body 15, small text 13, page titles 22, section titles 17, boost names 16) and slightly taller buttons.
  - Each boost shows its first sentence; **Details** opens the full description, **Less** closes it.
  - Long explanations on the pages are now one short line; the full text appears when you hold the mouse over it.
  - Restart needed, not admin and similar messages are tinted banners with a short text (details on hover).
  - The Boost page has a title; "Left out on purpose" on Game info is folded by default.
  - Shorter network warning on boost rows ("Reconnects your internet for a few seconds: applied after your next restart").

### 0.89.0 (2026-12-13)
- New optional boost **Xbox cloud-save sync tasks off** (XblGameSaveTask, XblGameSaveTaskLogon; Microsoft's service guidance lists them as fine to disable). Trade-off: Xbox / Game Pass games sync cloud saves only while the game runs.
- New optional boost **Family Safety background tasks off** (FamilySafetyMonitor, FamilySafetyRefreshTask and older names). Trade-off: Microsoft Family Safety limits and reports stop on this PC.
- **Telemetry scheduled tasks off** now also covers the device census tasks (Device Information) and NetTrace GatherNetworkInfo; it shows as "can be optimized" once so the new tasks get switched off.

### 0.88.0 (2026-12-13)
- **THE FINALS: Steam overlay off** is now marked "not recommended": it can raise FPS a little, but you lose the overlay's functions in THE FINALS (Shift+Tab, buying Multibucks, Steam screenshots, Steam game recording).
  It is also left out of "Turn on all".
- New optional boost **Wi-Fi: all antennas stay awake** (MIMO power save mode "No SMPS"), only for Wi-Fi cards whose driver has that setting.
- New optional boost **Wi-Fi prefers the fastest band** (Preferred band: 6 GHz, else 5 GHz), only for Wi-Fi cards whose driver has that setting; trade-off: less range.
- **Windows' background workers yield to the game** now also covers Windows Update Medic, server-initiated healing, the monthly Malicious Software Removal Tool scan, feature-update setup and the drive optimizer (below-normal CPU and low disk priority; they still run).
- Fix: a failed switch-back keeps what it already restored for more boost types (flow control, large send offload, packet coalescing, RSS queues, Steam overlay, the new Wi-Fi boosts).

### 0.87.0 (2026-12-13)
- THE FINALS has its own group in the side menu: **Game info** and **Game settings** instead of one long page. The readiness list moved from the Overview to Game info (it was shown twice); the Overview keeps one summary line.
- New boost category **THE FINALS** (first in the Boost tab): the six boosts that only concern the game moved there (high-performance GPU, above-normal priority, network priority DSCP 46, compatibility flags removed, two Defender exclusions). They are also on the Game settings page.
- New optional boost **THE FINALS: Steam overlay off**: the same as unticking the overlay in the game's Steam properties (Steam's own per-game OverlayAppEnable entry in `userdata\<account>\config\localconfig.vdf`). Only accounts that have THE FINALS, only that one entry, Steam must be closed (Steam writes the file when it exits), a copy of the file is kept in `%APPDATA%\FloppaBoost`, switching back restores the old entry. Trade-off: Steam needs the overlay for in-game purchases (Multibucks).
- New on Game info: **Recent game crashes**, read from THE FINALS' own crash reports (`%LOCALAPPDATA%\Discovery\Saved\Crashes`): time, game version and kind (GPU crash, access violation, out of memory, hang), hover for the game's error line, Open crash folder, and a button that copies the newest crash for a support ticket. Nothing is sent anywhere.

### 0.86.0 (2026-12-13)
- New look: the app now looks like a normal Windows system utility instead of a neon "gamer" tool.
  - Side menu on the left (Overview, Boost, Clean up, THE FINALS, Startup and apps) with the app name and version at the top.
  - Calm dark grey colours with one blue accent for buttons, switches and the selected page; the neon green is gone.
  - Headings in plain white, status colours (green, amber, red) only where they mean something.
  - Rounded cards with a soft border, filled pill labels instead of outlined boxes, slightly larger and evenly spaced text.
- PC checks use a coloured dot with a plain word (Good, Check, Fix, Info) instead of terminal-style OK/LOW/FIX tags; the anti-cheat list uses On/Off labels.
- The graphics and chipset driver rows only show the installed version and date: no age warning and no update advice.
- Fixed: short texts in the number cards were stretched word by word.
- Code: the Overview asks the registry for "Windows waits for a restart" at most every 5 s instead of every frame; all clippy warnings fixed (type names for background jobs, C string literals, typed transmutes).
- Nothing about the boosts, Clean up or THE FINALS settings changed. Drawn with shapes only, no emoji or symbol glyphs.

### 0.85.0 (2026-12-12)
- **Window no longer freezes on a switch (code audit):** a single switch (on without "restore point before every change", and every switch off), "Try again" and "Revert everything" ran apply/revert on the UI thread; boosts that call PowerShell, netsh or DISM froze the window for seconds (Revert everything for minutes). All of them now go through the background batch (`run_batch` / `run_revert`), with progress shown and the same problem list; power-plan carry-over works for switches off too, and Revert everything skips it. The synchronous `set`/`set_inner` are gone.
- Game settings: file state and newest backup are read when loading/saving instead of every frame (was a directory listing per frame on the THE FINALS tab); motion blur strength allows decimals.
- Clean up: Windows setup and Windows.old paths are built explicitly (clippy: joining a path starting with a separator); one duplicated branch removed.
- Built-in comp settings: FrameRateLimit 167 (the owner's choice, was 165).
- **New optional boost: Packet coalescing off** (`*PacketCoalescing` = 0, Microsoft's standardized INF keyword; only adapters whose driver has it, old value backed up, reconnects the adapter so it follows the network-boosts-after-restart setting). Packet coalescing holds received packets back to batch them for power saving, which adds delay in light, steady traffic like a game's. Rated Low, optional.
- Research for this round (2026 sources only): Windows-side gaming guides from Nov 2026 list only settings Floppa Boost already has (power mode, Game Mode, windowed-game optimizations, VRR, Game Bar recording off, startup apps); USO (UDP send offload) only splits large outgoing UDP datagrams, which game packets aren't, so no boost.
- Game settings shows the settings file's full path, found or not, last change time, locked or not, and an "Open folder" button (owner asked whether the right file is used). Checked on the owner's PC: the path is right (`%LOCALAPPDATA%\Discovery\Saved\Config\WindowsClient\GameUserSettings.ini`, game build discovery_12.07.x), and the game keeps the values there: `SaveGames\EmbarkOptionSaveGame.sav` only lists which options were touched (names like `GameplayOption.Display.FrameRateLimit`), no FPS value. The stuck 167 came from the file being read-only after saving during a match (0.82.0), so in-game changes couldn't be written.

### 0.84.0 (2026-12-12)
- **Fix (owner's report: Reload kept showing an old FPS limit):** saving during a match set the settings file read-only, and it stayed that way, so the game could not write changes made in its own menu (the file on the owner's PC was read-only with FrameRateLimit 167). Now a lock set by saving during a match is marked (`finals_lock_until_closed`) and removed when Game settings is opened or reloaded after the game is closed (the game has loaded the values by then and saves them itself afterwards). Switching the lock by hand turns this off. While the file is locked, an amber warning says that in-game changes are not saved.
- Hidden settings research continued: no new GameUserSettings.ini keys from 2026 sources beyond those already offered (research/FINALS_SETTINGS.md).

### 0.83.0 (2026-12-12)
- Clean up, "THE FINALS crash files and old logs": also `Saved\Config\CrashReportClient\UECC-*` (crash reporter folders). The owner's PC had 48 crash folders of 8-19 MB. Kept on purpose: SaveGames, the downloaded menu pictures, the shader pipeline caches, and everything in the install folder (checked by the launcher and the anti-cheat). Details and the crash analysis: research/FINALS_SETTINGS.md.

### 0.82.0 (2026-12-12)
- Game settings: two hidden input settings from 2026 community reports, `bViewAccelerationEnabled` and `bRawInputEnabled` in `[/script/engine.inputsettings]` (the second unconfirmed, labelled so). Switches for settings that aren't in the file show "not set (game default)" instead of a misleading Off. Research with sources and dates: research/FINALS_SETTINGS.md.
- View acceleration off and raw mouse input on are part of the built-in comp settings (owner's choice).
- Saving while the game runs is allowed: the game reads the file only at start, so nothing changes live and nothing touches the running process. The file is then set read-only so the game can't overwrite it when it closes; the values apply on the next start. "Lock the settings file (read-only)" shows and switches that state (locked, the game also can't save its own menu changes). Saving into a locked file unlocks it for the write and locks it again.

### 0.81.0 (2026-12-12)
- **My comp settings at the top** of Game settings, and built in: the owner's own values from his file (2026-12-12) are the default comp settings (`finals_settings::BUILT_IN`), with two changes: `MotionBlurScale` 0 (it was 65, but `MotionBlurMode=Off` already disables motion blur, so the strength did nothing) and the hidden `sg.LandscapeQuality` 0 (was 3 = Epic). A comp file counts as the owner's own only when saved with the button (marker line); the auto-saved file of 0.80.0 is ignored.
- **Hidden settings research:** the game's menu doesn't show `sg.ShadingQuality` and `sg.LandscapeQuality`; both are now in the list. Going below the lowest menu level is not possible through this file: Unreal clamps every quality group to its defined levels (0 = Low is the floor), and the lower-than-Low tricks other Unreal games use are console variables in Engine.ini, which THE FINALS ignores (community reports) and Floppa Boost doesn't write. `AudioQualityLevel` is already 0 on the owner's PC.

### 0.80.0 (2026-12-12)
- **THE FINALS tab: Game settings** (src/finals_settings.rs, owner's request). Edits only `%LOCALAPPDATA%\Discovery\Saved\Config\WindowsClient\GameUserSettings.ini`, the file the game's own menu writes, and only while the game is closed (process list check; the game overwrites the file when it closes). Never Engine.ini, never the running game: Embark's integrity rules flag programs that alter the game's files, memory or behaviour while it runs, so there is no in-game changing.
  - Settings (mapped from the owner's file and menu screenshots): Window Mode (0 Fullscreen, 1 Borderless Fullscreen, 2 Windowed, with LastConfirmed/Preferred kept equal), display width/height, VSync, AMD Anti-Lag 2, Frame Rate Limit, Upscaled Resolution, the ten quality levels (0 Low to 3 Epic), lens distortion, motion blur strength, mouse smoothing, Idle and Inactive Window Energy Saving. Upscaler method and mode, Field of View and sensitivity are not offered (token values unknown / not in this file).
  - Unknown lines stay untouched (line-based edit, CRLF kept). A backup goes to `%APPDATA%\FloppaBoost\finals_settings_backup` before every save (first original kept, plus last 10); "Undo last save". Read-only files are refused, not changed.
  - **My comp settings:** the owner's current file is saved as the comp profile on first open (`finals_comp_settings.ini`); the tab lists every setting that differs (e.g. after a patch reset) and puts them back with one confirmed click. Only the known settings are copied, the game's version and cache lines stay.

### 0.79.0 (2026-12-12)
- **New Clean up items** (src/clean.rs):
  - *Windows setup leftovers*: `$WINDOWS.~BT` and `$WINDOWS.~WS` on the Windows drive, files older than 10 days. Skipped while an update waits for a restart (`...\WindowsUpdate\Auto Update\RebootRequired` or `...\Component Based Servicing\RebootPending`) and while `Windows.old` exists, so going back to the previous version keeps working.
  - *Graphics driver crash reports*: `%SystemRoot%\LiveKernelReports` (written on driver timeouts, often GBs), older than 3 days. Moved out of "Crash dumps", which now also covers `%SystemRoot%\MEMORY.DMP` (single file; the Windows folder itself is never walked: new `files` list for single files).
  - *THE FINALS crash files and old logs*: `%LOCALAPPDATA%\Discovery\Saved\Crashes` and `\Logs`, only log/dump/report file types, older than 2 days, never `Saved\Config`. Skipped while the game runs (process list only).
  - *Older restore points* (unticked by default): every shadow copy of the Windows drive except the newest (`Win32_ShadowCopy`, sorted by InstallDate, `Remove-CimInstance`); freed space from free space before/after.
  - Every item can have a guard checked when measuring and again right before cleaning.
- **Clean up page:** compact rows (name and size on one line, one short line, full text on hover); items with something found come first, biggest first; "Nothing found right now (N)" is folded but ticked items there are still cleaned, because every folder is walked again while cleaning (measuring is a snapshot; it also shows "N newer kept" for files under the age limit, so 0 KB is explained). The button shows the selected total ("Clean 4.2 GB", plus items Windows measures itself) and is greyed out with nothing selected. Results: freed per item, biggest first, files left alone, notes, and free space before and after. Ticks are saved in settings.json (`clean_sel`). All items are measured in parallel in the background.

### 0.78.0 (2026-12-12)
- **Problem list instead of one short message:** a batch (Apply recommended, Turn on all, Reapply) with failures opens a "What didn't work" window listing every failed boost with its reason (and a skipped restore point), with "Copy list". "Problems (N)" on the Boost tab and a link in the bottom bar reopen it from the per-boost errors at any time. "Revert everything" collects its failures the same way instead of always saying everything was put back, and now also cancels network boosts waiting for a restart.
- **Conflicts checked between all 148 boosts.** The audit already fails on two boosts writing the same registry value, task, power setting, service or Windows feature. Two real interactions it can't see were found and fixed:
  - *Power plan vs. per-plan power boosts:* CPU and power boosts are stored inside the active power plan, so switching the plan (on or off) silently dropped them to "Can be optimized". Before a plan switch the app now notes which per-plan boosts are on and puts them on again in the new plan right after (single switch and batches; logged "kept after the power plan switch").
  - *SysMain off vs. memory compression / page combining off:* the memory manager agent runs inside SysMain, so with SysMain disabled memory compression is already off and the MMAgent setting can't be changed (failed before). Both MMAgent boosts now show "Not needed while SysMain is off". Both boosts stay: SysMain off also drops app preloading (slower app starts), the MMAgent boosts don't.
  - Checked and fine: hibernation vs Fast Startup, black desktop vs slideshow pause, power mode vs power plan (already handled by reasons), visual effects vs animations (separate settings), LSO vs checksum offload, Delivery Optimization peer uploads vs bandwidth limit, Defender boosts.
- **Less work while the window is open:** CPU name and Insider check are read once; the recent-changes list re-reads history.log only after a change or every 10 s instead of every frame; the THE FINALS tab caches the game file check for 5 s; the "Try again" check for task boosts no longer starts PowerShell while drawing.

### 0.77.0 (2026-12-12)
- **Office telemetry stuck on "Can be optimized" (owner's PC, found in history.log):** every switch-on was logged as done, but none of the four Office telemetry tasks exist there, so there was nothing to switch off. The "not available" check for task boosts looked at the whole task backup list, which five task boosts share; it was not empty (other boosts' tasks), so the Office boost never counted as not available. It now checks only the boost's own tasks, shows "Not needed: none of these scheduled tasks exist on this PC", and switching on with no tasks reports that instead of a silent success.
- **Network boosts that reconnect the internet wait for the next restart (owner's request, default).** Changing a network adapter setting makes Windows restart the adapter, so the internet drops for a few seconds. Affected (`tweaks::reconnects`): energy-efficient Ethernet, interrupt moderation, NIC buffers, flow control, LSO, RSS on, RSS base CPU, RSS queues, RSC, checksum offload, Wi-Fi roaming, adapter power saving. Each of these rows shows a warning. With "Apply network boosts right away" off (default, `net_now: false` in settings.json), switching one on adds its id to `net_queue` in backup.json (status "Waiting", counted as pending restart) and registers the scheduled task "Floppa Boost network boosts after restart" (at sign-in of the current user, 20 s delay, highest run level, 10 min limit) that runs `FloppaBoost.exe --apply-network`: it applies the queued boosts with no window, logs them to history.log ("(after restart)" or "FAIL ... after restart") and removes itself. Switching a waiting boost off removes it from the queue (and removes the task when the queue is empty). Switching off or reverting an applied network boost still happens right away. With the setting on, everything applies immediately as before.
- New optional boosts (all off by default, all reversible):
  - **Diagnostic Policy Service off** (`DPS`, ServiceOff): problem detection and the resource usage history (SRUM). Trade-off: troubleshooters and Task Manager's App history stop.
  - **GPU energy meter off** (`GpuEnergyDrv` driver service, start 4, restart): only feeds Task Manager's GPU power columns. Not the graphics driver; AMD driver untouched. Rated "No FPS effect".
  - **DNS asks one network at a time** (`HKLM\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient DisableSmartNameResolution = 1`, Microsoft security baseline setting).
  - **Menus open without delay** (`HKCU\Control Panel\Desktop MenuShowDelay` "400" to "0").

### 0.76.0 (2026-12-12)
- **Restore point setting** (Boost tab, saved in settings.json as `restore_mode`): *Once a day, before the first change* (default, as before), *Before every change* (every batch and every single switch-on; single switches then run in the background batch so the window stays responsive), *Never* (no automatic restore points; the manual button stays). For "before every change" Windows' one-per-24-hours limit (`HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore SystemRestorePointCreationFrequency`, minutes, 0 = no limit) is set to 0 for that one restore point and the previous value is written back right after; the manual "Create restore point" button uses the same.
- Texts follow the setting (Overview, Turn on all confirmation, tooltips, website safety page); "1 boosts" grammar fixed.
- **Reapply (N)** (Boost tab, next to Turn on all): runs apply again for every boost whose status is On or Pending, also the ones Windows already had ("already optimized"), skipping the check that normally leaves finished boosts alone. Fixes boosts where one part was changed back by Windows, an update or another tool while the part Floppa Boost checks still looks right. Left out: the removal kinds (Windows features, pen input, BitLocker, reserved storage), because running them again only starts long jobs for nothing, and boosts that are not available. The backup keeps the first old value it saved, so switching off still restores the original setting; boosts that were "already optimized" are recorded as changed by Floppa Boost afterwards. Restore point as set under Restore points.
- **Task boosts whose tasks come back** (the Office telemetry tasks on the owner's PC stayed "Can be optimized"): a task Floppa Boost switched off before (it is in the backup's task list) that is on again now was switched back on by Windows or its own program (Office Click-to-Run). Such tasks no longer count as "can be optimized": when every task still on is one of these (or refused), the boost moves to "Not available" with the reason, and "Try again" tries once more. The switch-off check now waits 3 seconds before reading the task back, so an immediate switch-back is caught on the first try.
- **Automatic update checks can be switched off** ("Check automatically (every 30 min)" next to the version line, saved as `no_auto_update`). Off: no check on start and none every 30 minutes; "Check for updates" still checks once on request. Switching it back on checks right away.

### 0.75.0 (2026-12-12)
- **Overview layout bug (from the owner's screenshot):** the five number cards were frames with a 200 px minimum width in a wrapping row. egui wraps only widgets whose size is known in advance, so the frames never wrapped; at the default 900 px window the row was ~1,050 px wide, and egui widens the page to its widest row, so the progress bar, the small texts and every frame below ran past the right edge. Cards now use `stat_grid`: as many per row as fit at 170 px, equal widths via `ui.columns`.
- **Overview rows are the Boost tab rows:** switch, name, impact and badges, status, description, trade-off; "Try again" for refused boosts. Recommended and optional sections sorted most impactful first. "Already optimized", "Optimized by Floppa Boost" and "Not available" fold away by default (~105 rows before). "Optional extras (off) (19)" renamed "Optional extras not on yet (19)"; the old text said every optional boost has a trade-off and to hover rows.
- **Turn on all** also on the Overview; its confirmation window is drawn at app level, so it works from any tab.
- **Startup and apps:** heading with Refresh at the top; the four parts (startup apps, program services, scheduled tasks, preinstalled apps) are foldable sections with counts.
- THE FINALS tab: the game-folder box sizes to the window instead of a fixed 460 px.
- **Fixed: boosts that never turned on with no error ("Microsoft Office telemetry tasks off").** Scheduled-task boosts now read each task's state back right after `Disable-ScheduledTask`. A task that stays on (protected, or Office's Click-to-Run switching it straight back on) is reported as "Windows kept the task ... switched on" and remembered as refused, instead of the row staying "Can be optimized" forever after every click. The "refused" note no longer says "adapter or device" for tasks.
- Code check: `cargo clippy` found no correctness problems; 35 style fixes applied automatically (simpler `map_or`, `contains`, `sort_by_key`...), 23 naming/type-style notes left as they are. Logic tests and the rule check pass.
- Layout check: a small Linux test window built from the same helper code (stat_grid, toggle, badge, row layout) rendered at 1150, 900 and 700 px (the app's minimum).

### 0.74.0 (2026-12-12)
- **Boost tab reworked:** search box; filters for status (not on yet / on / not available here), category and recommended only; order "Most impactful first" (default, groups High / Medium / Small / No FPS effect) or "By category" (most impactful first inside each area). Rows: toggle on the left, name and badges wrap beside it, trade-off line where a boost changes how Windows works.
- **Turn on all:** switches on every boost that is off. A confirmation lists the boosts with a trade-off (`tweaks::trade_off`) and offers "skip these"; BitLocker is never included. Same restore point and batch as Apply recommended.
- **Impact ratings redone for THE FINALS** (4 levels instead of 3, 114 of 144 used to be "small"): 9 High, 29 Medium, 51 Small, 55 No FPS effect. Rule: how much a boost can help when it applies on the PC. List and reasons in research/RESEARCH.md.
- **Fixed:** the "Unused Windows features" category (10 boosts since 0.67) was missing from the Boost tab. Rows with long text (update notice with its OK button, Startup tab intro with Refresh, warnings) used non-wrapping rows and pushed buttons out of the window; all rows wrap now.
- **Same name everywhere:** "Optimize the rest" (Overview) and "Apply all recommended" (Boost tab) are now both "Apply recommended".
- **Faster checks:** all network boosts read one shared adapter snapshot (one PowerShell run with UTF-8 output; concurrent checks wait for it instead of each starting their own). Logic tests cover the parsing and every selector, including German driver texts.
- Website: features page has the impact ranking (High and Medium lists) and impact tags; boosts are sorted most impactful first inside each area.

### 0.73.0 (2026-12-12)
- New optional boosts: Windows kernel and drivers stay in RAM (DisablePagingExecutive); large send offload off (*LsoV1IPv4 / *LsoV2IPv4 / *LsoV2IPv6); more network receive queues (*NumRssQueues to the driver's maximum); prefer IPv4 over IPv6 (DisabledComponents 0x20, left alone if the value was already changed).
- Improved "CPU clocks up fast, down slow": adds the autonomous activity window (1 ms). Microsoft documents the 0.70 settings as not applicable on CPUs in CPPC autonomous mode (current Ryzen and Intel), so the boost did nothing there.

### 0.72.0 (2026-12-12)
- Second audit pass: "THE FINALS uses the high-performance GPU" replaced the game's whole per-app graphics string (`HKCU\Software\Microsoft\DirectX\UserGpuPreferences\<exe>`) with `GpuPreference=2;`, dropping other per-app choices from Settings > Graphics (Auto HDR, windowed-game optimizations). It now changes only the GpuPreference entry; the check reads that entry exactly. Logic test added (dx_merge).

### 0.71.0 (2026-12-12)
- New optional boost: TCP packet bundling (RSC) off on wired adapters (Disable-NetAdapterRsc), the TCP counterpart to URO. THE FINALS is UDP, so this mainly helps other traffic; reversible.
- Full check of every boost (see research/RESEARCH.md, "v0.71.0 audit"):
  - "Game threads get higher priority (MMCSS)": Microsoft's MMCSS docs say the High category is for pro audio and treats Priority as 2, and SFIO Priority is unused, so 0.70 effectively only raised the category. Now only Priority 2 -> 6 inside the Medium (foreground) category; existing installs get Scheduling Category and SFIO Priority restored from the backup on start.
  - Backup check "changed by Floppa Boost" no longer rebuilds the whole boost list on every call (it ran ~20,000 times per redraw of the Overview).
  - "Not available" reasons for network boosts (RSS base CPU, RSC, URO, flow control) and category-specific fallback texts (no more "graphics card" text on network boosts); reasons are computed in the background check and only read by the UI.
  - Server and IP Helper (0.67) now show "Optimized by Floppa Boost" correctly (generic service check).
  - RSS base CPU and RSC texts mention the one-second connection drop.

### 0.70.0 (2026-12-12)
- New optional boosts: game threads get top priority (MMCSS Games profile); memory compression off; page combining off; CPU clocks up fast, down slow (plugged in); network throttling off; flow control off; UDP packet bundling (URO, Windows 11 24H2+) off; network data usage monitor (Ndu) off; fewer service host processes; network interrupts moved off CPU core 0 (RSS base processor).
- Memory compression shows "Not needed" when SysMain is off (Windows doesn't compress memory without it).
- Note: Win32PrioritySeparation 0x26 is already covered by the existing "Processor scheduling: Programs" boost, so no duplicate was added.

### 0.68.0 (2026-12-11)
- New boosts: lock screen widgets off (recommended); Chrome and Edge don't download their ~4 GB local AI model; apps can't load Windows' on-device AI models; no Office.com files in File Explorer Home; no online tips in Settings; apps aren't reopened after a restart; LLMNR off.
- Removable Windows features: Fax and Scan, Math Input Panel, OpenSSH Client, the Recall feature.
- Windows features that aren't installed now show "Not needed" instead of looking switched on.
- Startup and apps can remove Microsoft Office (Click-to-Run, with Office's own uninstaller), Microsoft Journal, Whiteboard and promoted apps (Spotify, TikTok, Instagram, Facebook, Disney+, Prime Video, Netflix, LinkedIn, Candy Crush), each only shown when installed.

### 0.67.0 (2026-12-11)
- New optional boosts for Windows parts a gaming PC doesn't need: office and kiosk services (recommended), file sharing server, IP Helper, Connected Devices Platform; removable Windows features (legacy Media Player, printing extras, server network extras, IE mode / Steps Recorder / PowerShell ISE / Hello Face, VBScript, WMIC); drive encryption (BitLocker) off; reserved storage off.
- OneDrive can be removed in Startup and apps.
- The rule check also covers service groups and Windows features, and blocks Hyper-V, Virtual Machine Platform, Sandbox, DirectX and Defender features.

### Website (2026-12-11)
- floppaboost.pages.dev is now several short pages instead of one long one: home, download (with the virus-warning help), all boosts, safety, patch notes, live stats, privacy policy, terms and license, contact. Built by `tools/build_site.py` from the app's own data.
- Live stats like floppamining.com's (shared counter worker), plus download and app-update totals.
- Ready for search engines: sitemap, robots.txt, llms.txt, RSS feed, structured data, share picture, IndexNow, strict security headers.

### 0.66.0 (2026-12-11)
- Audit: a scheduled task that two boosts both switched is now in only one, so switching one boost back can't undo the other.
- "Fast Startup off" shows "Not needed" when hibernation is off; "Wallpaper slideshow paused" shows "Not needed" without a slideshow.
- "Power throttling off" is now optional: it works against the game and the background-workers boost; only useful for apps like OBS recording in the background.

### 0.65.0 (2026-12-11)
- New: Windows AI Fabric service off (local AI models that can hold GBs of RAM), Program Compatibility Assistant service off.
- Startup and apps: Cross Device Experience Host ("Mobile devices") can be removed.
- Background workers boost no longer touches Office, Adobe, Dropbox, Opera and Firefox updaters (old values restored).
- Service boosts for services your Windows doesn't have show "Not needed".

### 0.64.0 (2026-12-11)
- New: Windows services that start with every boot but aren't needed on a gaming PC, each switchable back: Downloaded Maps Manager (recommended), AutoPlay detection, Print Spooler, Mail and calendar sync, Distributed Link Tracking (optional). Microsoft marks them OK to disable.
- Start search boost: also stops Cloud content search (OneDrive, Outlook, work account).
- Switching a service back restores "Automatic (delayed start)" exactly.
- New: pen handwriting recognition can be removed (the "Microsoft Ink Handwriting" entries that come back by themselves in Installed apps).
- Startup tab is now "Startup and apps": preinstalled Windows apps such as News, Weather, Clipchamp, Teams or Copilot can be removed one by one and reinstalled from the Store.

- **0.63.0** (2026-12-11): extra diagnostic logs and memory dumps not collected (new); more updaters and game launchers get below-normal priority. Details in research/RESEARCH.md.
- **0.62.0** (2026-12-10): Bluetooth Swift Pair listening off, app inventory scanning off, Program Compatibility Assistant off, Microsoft Office telemetry tasks off (all recommended). Details in research/RESEARCH.md.
- **Website** (2026-12-10): floppaboost.pages.dev redesigned: download, a live preview of the app's switches, an obvious "expect a virus warning and an admin prompt" section with the exact clicks and the file's SHA-256 (read from version.json), what it changes, what it never touches, Patreon (patreon.com/kianfloppa), not-affiliated note. Fonts Chakra Petch and Atkinson Hyperlegible are self-hosted in `updates/fonts` (SIL OFL, licence files included), no third-party requests. `release.sh` keeps the version and the boost count on the page up to date.
- **0.61.0** (2026-12-10): **Removed** the "Maximum performance" button from 0.60.0 at the user's request (no presets). Boosts that it switched on stay on and can be switched off one by one on the Boost tab.
- **0.60.0** (2026-12-10): "Maximum performance (+N optional)" button on the Overview: lists the optional boosts that lower background load or latency together with what each one costs, then switches them on in one run (same batch as "Optimize the rest"; every one can be switched back off). Left out on purpose: VRR, Auto HDR, black desktop / plain fonts / RGB, "keep the graphics driver", disk-space-only boosts, crash reports. THE FINALS' compressed game files: the read-only check now has an "Unpack the game files" button (`compact /u /s /a /i`, refuses while the game runs).
- **0.59.0** (2026-12-10): Fixes from a user report (NVIDIA PC stuck at "66 of 90" with a restart message that stayed after restarting).
  - **Restart message:** names exactly what waits; restart boosts are remembered across app starts until the next real restart (`%APPDATA%\FloppaBoost\restart.json`, boot time from `GetTickCount64`, so a Fast Startup "Shut down" doesn't count and the message says so); shows when Windows was last really restarted. Anything still not active after a real restart moves to "Not active after a restart" with the reason instead of asking for another restart.
  - **Memory Integrity switched on but not running:** read-only diagnosis: virtualization off in BIOS (CPUID hypervisor bit + `PF_VIRT_FIRMWARE_ENABLED`; the app never changes BIOS settings), `hypervisorlaunchtype Off` in the boot settings (`bcdedit /enum {current}`, read only; shows the command to fix it), otherwise a blocking driver.
  - **Overview:** the bar counts recommended boosts only ("N of M recommended boosts on"); optional extras are counted and listed separately; recommended rows come first; hover a row for its full description; the last error of a boost stays on its row.
  - **Stuck boosts:** adapter, device, RSS and scheduled-task boosts keep going when Windows or a driver refuses one item, remember the refused items and leave them out of the status (`refused` in backup.json, "Try again" button, cleared when the boost is switched off). Defender boosts show "not available" when Windows Defender isn't running (another antivirus).
  - **Startup apps tab:** Store / MSIX apps with a startup task (Copilot, Teams, Phone Link, Spotify ...; `SystemAppData\<package>\<task>\State` 2 = on, 1 = off, the same values as Task Manager), the all-users Startup folder, and a new section "Scheduled tasks of installed programs" (tasks outside `\Microsoft\`, with when they run; switch = Disable / Enable-ScheduledTask, remembered in backup.json). Same skip list as services: Windows, drivers, AMD, NVIDIA, Intel, Realtek, security software, anti-cheat.
- **0.58.0** (2026-12-10): Startup apps tab: new section "Background services of installed programs". Lists auto-start services whose program file is outside the Windows folder (plus the Nahimic service), with maker, path and a switch that sets the service to Manual (`sc config <name> start= demand`); the old start mode is backed up and restored by the same switch. Never listed: Microsoft, AMD, NVIDIA, Intel, Realtek, security software, anti-cheat. Read item by item for this round: HoneCtrl, Ancel's Performance Batch, Batlez Tweaks, PC-Optimization-Hub (nothing new that is safe; see research notes).
- **0.57.0** (2026-12-10): **Removed all five AMD graphics driver boosts** from 0.56.0 at the user's instruction ("dont touch amd drivers"). Floppa Boost no longer reads or changes AMD driver settings. A value that 0.56.0 changed is put back once from the backup at the first start; after that the driver interface is never called.
- **0.56.0** (2026-12-10) *(withdrawn in 0.57.0)*: AMD graphics driver settings through AMD's official ADLX interface (`amdadlx64.dll`, loaded from System32 only, in a separate helper process `FloppaBoost.exe --adlx`): Radeon Chill off, V-Sync not forced on (mode "off, unless application specifies"), optional: Frame Rate Target Control off, Enhanced Sync off, Anti-Lag on. Global settings only, old values backed up; shows "not supported" without an AMD driver. No GPU tuning (clocks, voltage, fans) and no undocumented driver registry values.
- **0.55.0** (2026-12-10): **Removed** "Game sound stays at full volume during voice calls" after user feedback ("not even an optimization"): Floppa Boost only carries performance settings; an applied value is restored automatically. New: "Set N Hz now" button on the Overview refresh-rate check (`ChangeDisplaySettingsEx`: tested with `CDS_TEST`, applied for the session only, saved with `CDS_UPDATEREGISTRY` only after "Keep" within 15 s, otherwise reverted). Optional: game launcher helpers yield to the game (IFEO `CpuPriorityClass` = 5 for steamwebhelper.exe, EpicWebHelper.exe), Brave background mode off (policy, only offered when Brave is installed).
- **0.54.0** (2026-12-10): Read winscript and Sophia Script item by item. New: Windows' background workers yield to the game (IFEO `PerfOptions` `CpuPriorityClass` = 5 and `IoPriority` = 1 for TiWorker, MoUsoCoreWorker, mscorsvw, ngen, ngentask, CompatTelRunner, DeviceCensus, SearchIndexer / ProtocolHost / FilterHost, SrTasks and the Edge / Google / Brave / OneDrive updaters), three more tasks off (`Application Experience\StartupAppTask`, `Autochk\Proxy`, `Speech\SpeechModelDownloadTask`). Optional: no audio ducking during calls (`HKCU\Software\Microsoft\Multimedia\Audio\UserDuckingPreference` = 3), Dynamic Lighting off (`HKCU\Software\Microsoft\Lighting\AmbientLightingEnabled` = 0), six more autologger sessions off (LwtNetLog, WiFiSession, Cellcore, AppModel, CloudExperienceHostOobe, DataMarket; restart).
- **0.53.0** (2026-12-10): Read Win11Debloat, the ReviOS playbook and GamingPCSetup item by item. New: firmware-installed mainboard software off (`Session Manager\DisableWpbtExecution` = 1, restart), Game Bar start-up tips and controller shortcut off (`HKCU\Software\Microsoft\GameBar` `ShowStartupPanel`, `UseNexusForGameBarEnabled` = 0). Optional: devices don't auto-install maker apps (`Device Installer\DisableCoInstallers` = 1, `Device Metadata\PreventDeviceMetadataFromNetwork` = 1), Windows' background benchmark and memory test off (tasks `Maintenance\WinSAT`, `MemoryDiagnostic\*`), Chrome background mode off (policy `BackgroundModeEnabled` = 0, only offered when Chrome is installed), Windows crash reports off (`Windows Error Reporting\Disabled` = 1). **Removed:** "Search indexing pauses while you game" from 0.52.0: reported by the user as failing with "could not open ... SystemIndex"; Windows protects that key from administrators, and the boost was pointless next to "Search indexing off". Leftover backup entries are cleaned up automatically.
- **0.52.0** (2026-12-10): Read optimizerDuck's source (62 tweaks) item by item. New: search indexing pauses while gaming (`HKLM\SOFTWARE\Microsoft\Windows Search\Gather\Windows\SystemIndex\RespectPowerModes` = 1, restart), telemetry trace sessions off (`Control\WMI\Autologger\Diagtrack-Listener` and `SQMLogger` `Start` = 0, restart; skipped on Insider PCs), network receive / transmit buffers at maximum (optional; standardized `*ReceiveBuffers` / `*TransmitBuffers` set to the driver's maximum, old values backed up).
- **0.51.0** (2026-12-10): Line-by-line comparison with valleyofdoom's PC-Tuning guide. New: device power saving off for all devices except network adapters (WMI `MSPower_DeviceEnable` in `root\wmi`, `Enable = $false`; changed devices are backed up by instance name), Fast Startup off (`Session Manager\Power\HiberbootEnabled` = 0), Store apps don't update by themselves (optional; policy `WindowsStore\AutoDownload` = 2), no 8.3 short names for new files (optional; `NtfsDisable8dot3NameCreation` = 1, restart).
- **0.50.0** (2026-12-10): New (optional, Visual): "Desktop background: solid black" (`SPI_SETDESKWALLPAPER` with an empty path, `SetSysColors(COLOR_DESKTOP)`, `Control Panel\Colors\Background` = "0 0 0", `Explorer\Wallpapers\BackgroundType` = 1; old wallpaper path, colour and type are backed up) and "Visual effects: absolute minimum" (SPI 0x1012 menu fade, 0x1018 tooltip fade, 0x101A cursor shadow, `SPI_SETFONTSMOOTHING` off, `Explorer\Advanced\IconsOnly` = 1). Both are about the leanest desktop; no FPS gain is claimed for fullscreen games.
- **0.49.0** (2026-12-10): Cleanup review. Fixed: the DISM progress reader cut its text buffer at a fixed byte position and computed the percentage start with `index + 1`; DISM's output is not UTF-8, so on German and other non-English Windows the cut could land inside a character and crash the cleanup thread, leaving the tab on "Cleaning" forever. Both now work on character boundaries (unit tests with replacement characters, "7,5 %" and non-breaking spaces). Hardening: every status check, every boost in "Optimize the rest" and every cleanup category runs inside `catch_unwind`, so one internal error is reported for that item instead of freezing the app.
- **0.48.0** (2026-12-10): Review of boosts that are wrong for some PCs or depend on each other. (1) Windows Insider PCs (`HKLM\SOFTWARE\Microsoft\WindowsSelfHost\Applicability` BranchName / IsBuildFlightingEnabled): "Diagnostic data: required only" and "Telemetry service off (DiagTrack)" are skipped, and show a note if already applied, because Microsoft only delivers Insider builds with optional diagnostic data on. (2) "Energy saver off" now runs before the power plan and power mode boosts, because Windows locks the power mode while Energy saver is on. (3) New (optional): wallpaper slideshow paused on AC (power setting 0d7dbae2…/309dce9b… = 1).
- **0.47.0** (2026-12-10): New: Energy saver off (`HKLM\SYSTEM\CurrentControlSet\Control\Power\EnergySaverState` = 2, `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\whesvc\ECP_WhatIf` = 1 (0 = adaptive), policy value `HKLM\SOFTWARE\Policies\Microsoft\Power\EnergySaver\EnableEnergySaver` removed). Old values are backed up.
- **0.46.0** (2026-12-10): Overlap check across all boosts: no two boosts write the same registry value, power setting, service, scheduled task or DirectX setting (scripted scan of `tweaks.rs`). One hidden overlap fixed: "Visual effects: performance mode" wrote `UserPreferencesMask` directly while "No animations" changes the same value through `SystemParametersInfo`, so one could undo the other. Visual effects now uses `SystemParametersInfo` too (SPI 0x1002/1004/1006/1014/1016/1024 + SPI_SETDRAGFULLWINDOWS, live, no sign-out) and no longer touches client-area/window animations. Values saved by 0.42 to 0.45 are still restored on switch-back.
- **0.45.0** (2026-12-10): Code review fixes, no new boosts. (1) "Telemetry tasks off" and "Background diagnostic tasks off" shared one backup list: switching one back re-enabled the other's tasks too; each now restores only its own tasks. (2) If switching a boost back failed half-way (for example a network adapter was renamed), the remaining original values were dropped from the backup; failed entries now stay in the backup, adapters and tasks that no longer exist are skipped, and all other backup values are put back on failure. (3) "Search indexing off" and "SysMain off" showed "already optimized" instead of "by Floppa Boost" after being applied. (4) Graphics power settings: the value is checked against the indexes the driver lists (`powercfg /qh`), ATI PowerPlay / Intel / AMD slider use the highest listed index, so an index the driver doesn't know is never written. (5) NTFS last-access value read as `value & 3` (user-managed 0x80000000/1 were read as system-managed).
- **0.44.0** (2026-12-10): App performance, no new boosts. Status of all boosts is checked on up to 8 threads (`status_all`). Power settings are read with `PowerReadACValueIndex` / `PowerGetActiveScheme` (powrprof) instead of one `powercfg /qh` process per setting; powercfg stays as fallback when the API returns an error. Read-only PowerShell / powercfg queries are cached for 5 s and the cache is cleared before and after every change. External tools are awaited with `WaitForSingleObject` on the process handle instead of polling every 50 ms.
- **0.43.0** (2026-12-10): New (optional): network interrupt moderation off (standardized `*InterruptModeration` keyword = 0 on connected physical adapters; old values backed up).
- **0.42.0** (2026-12-10): New (optional): visual effects performance mode (VisualFXSetting 3, DragFullWindows 0, UserPreferencesMask 90 12 03 80 10 00 00 00 as in WinUtil, TaskbarAnimations / ListviewAlphaSelect / ListviewShadow / EnableAeroPeek 0; FontSmoothing and thumbnails untouched; sign out to apply).
- **0.41.0** (2026-12-10): New: Fault Tolerant Heap off (`HKLM\SOFTWARE\Microsoft\FTH\Enabled` = 0, restart). "Remove old compatibility settings from THE FINALS" now also removes the FaultTolerantHeap layer from the game's exes (AppCompatFlags\Layers, HKCU and HKLM).
- **0.40.0** (2026-12-10): New: graphics power settings at maximum performance on AC (ATI PowerPlay f693fb01…/191f65b5… = 2, Intel Graphics Power Plan 44f3beca…/3619c3f2… = 2, switchable graphics GPU preference e276e160…/a1662ab2… = 2, AMD power slider c763b4ec…/7ec1751b… = 3; only those present). THE FINALS tab: "Clear shader caches" button following Embark's stutter article (AMD\DxCache + DxcCache, LocalLow\AMD\DxCache, NVIDIA\DXCache, Intel\ShaderCache, D3DSCache; refuses while the game runs, skips files in use, never follows links). Compared with WinUtil and Winhance (see research).
- **0.39.2** (2026-12-10): Windows variable refresh rate made optional (not recommended): it only affects games without native VRR support, so it does nothing for THE FINALS; clearer description (Blur Busters: above the VRR range with V-Sync off, VRR disengages and adds no frame delay).
- **0.39.1** (2026-12-10): Corrected the Auto HDR description: THE FINALS has no native HDR (Steam community, 2023-2024), so Auto HDR is how it gets HDR on an HDR monitor.
- **0.39.0** (2026-12-10): New: Windows variable refresh rate on (`DirectXUserGlobalSettings` VRROptimizeEnable=1), Auto HDR off (optional, AutoHDREnable=0; missing key = off). Checked and not added: Xbox Mode (LTT Labs measured no FPS gain, only 0.6-1.2 GB less committed memory at idle), Auto SR (Copilot+ PCs with NPU only), Advanced Shader Delivery (Store / Xbox app games only so far).
- **0.38.0** (2026-12-10): New: network checksum offloads on (standardized NDIS keywords *IPChecksumOffloadIPv4, *TCP/UDP/TCPUDPChecksumOffloadIPv4/6 set to 3 = Rx & Tx Enabled, or the highest value the driver offers; old values backed up).
- **0.37.0** (2026-12-10): New (optional): Defender process exclusions for THE FINALS' exes by full path (`Add-MpPreference -ExclusionProcess`), so files the game opens outside its folder skip real-time scanning. Respects "Leave all Windows Defender settings untouched"; only exclusions Floppa Boost added are removed on revert.
- **0.36.0** (2026-12-10): New: full CPU speed on latency hints (LATENCYHINTPERF / LATENCYHINTPERF1 619b7505-003b-4e82-b7a6-4dd29c300971/72 = 100 % on AC).
- **0.35.0** (2026-12-10): New: Maximum processor state 100 % (PROCTHROTTLEMAX / PROCTHROTTLEMAX1 bc5038f7-23e0-4960-96da-33abaf5935ec/ed), no CPU frequency cap (PROCFREQMAX / PROCFREQMAX1 75b0ae3f-bce0-45a7-8c89-c9611c25e100/101 = 0 MHz), system cooling policy Active (94d3a615-a899-4ac5-ae2b-e4d8f634367f = 1); all AC only, already-correct values show as optimized.
- **0.34.0** (2026-12-10): Fixed: DSCP 46 boost failed with "Policy name may not contain any of the following symbols: \\()/#*[]" (names are now "Floppa Boost THE FINALS Discovery" / "...Discovery-d" / "...Discovery-e"). New: background diagnostic tasks off (Power Efficiency Diagnostics AnalyzeSystem, DiskDiagnosticDataCollector, Application Experience MareBackup, Maps MapsUpdateTask / MapsToastTask).
- **0.33.0** (2026-12-10): New: THE FINALS traffic marked DSCP 46 (`New-NetQosPolicy` for Discovery.exe / Discovery-d.exe / Discovery-e.exe, DSCPAction 46, all network profiles; `HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\QoS\Do not use NLA` = "1" so the policy applies on non-domain PCs). Revert removes the policies and restores the old NLA value.
- **0.32.0** (2026-12-10): New: CPU throttle states off (processor setting 3b04d4fd-1cc7-4f23-ab1c-d1337819c4bb = Disabled on AC), device idle policy Performance (fea3413e…/4faab71a-92e5-4726-b531-224559672d19 = 0 on AC), Wi-Fi roaming aggressiveness lowest (driver property containing "Roam", set to the value shown as Lowest, else Disabled; old values backed up).
- **0.31.0** (2026-12-10): New: NVMe SSD deep sleep off (Primary + Secondary NVMe Power State Transition Latency Tolerance fc95af4d… / dbc9e238… = 0 ms on AC, as in Windows' Performance scheme). Repository made public under the MIT license.
- **0.30.0** (2026-12-10): New: USB 3 link power saving off (power setting 2a737441…/d4e98f31…, AC = Off) and SATA link power saving off (0012ee47…/0b2d69d7… HIPM/DIPM, AC = Active). Removed "Keep the DirectX shader cache during automatic cleanup": AMD and NVIDIA store DX12 shaders in their own driver caches, which Windows cleanup doesn't touch, so it had next to no effect; users who had it on get their original Autorun value restored automatically.
- **0.29.0** (2026-12-10): New (optional): Windows doesn't swap your graphics driver (Device installation settings = No: `Device Metadata\PreventDeviceMetadataFromNetwork` = 1 and `DriverSearching\SearchOrderConfig` = 0), per AMD support article GPU-KB205. Energy-Efficient Ethernet off now also turns off Realtek PowerSavingMode / GigaLite and Intel SipsEnabled (System Idle Power Saver) when the driver offers them.
- **0.28.0** (2026-12-10) (removed again in 0.30.0): New: keep the DirectX shader cache during Windows' automatic cleanup (`HKLM\...\Explorer\VolumeCaches\D3D Shader Cache\Autorun` = 0; only skipped when the handler key doesn't exist). Manual cleanup still works.
- **0.27.0** (2026-12-10): New: Location services off (optional; `CapabilityAccessManager\ConsentStore\location` Value = Deny, the Settings switch). New check: only Wi-Fi connected (`Get-NetAdapter -Physical`, NdisPhysicalMedium 9 = 802.11).
- **0.26.0** (2026-12-10): PCIe lane check for all GPU vendors: `Get-PnpDeviceProperty` DEVPKEY_PciDevice_CurrentLinkWidth / MaxLinkWidth, walking up through same-vendor bridges (AMD Radeon cards have an internal PCIe switch, so the outermost AMD device is the real slot link; the CPU root port is ignored so x8 cards don't show a false warning). nvidia-smi stays as fallback. Intel GPUs skipped (Intel root ports share the vendor id).
- **0.25.0** (2026-12-10): New: limit background update downloads to 25 % (`HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization\DOPercentageMaxBackgroundBandwidth` = 25; default 0 = dynamic). Revert removes the policy value.
- **0.24.0** (2026-12-10): New: SysMain (Superfetch) off (optional, `SysMain` service, original start type restored). New check on AMD CPUs: installed "AMD Chipset Software" version (Uninstall registry), warning below 7.01.08.129 (adds the AMD Application Compatibility Database driver).
- **0.23.0** (2026-12-10): New: remove old compatibility flags from THE FINALS' exes (`AppCompatFlags\Layers` in HKCU and HKLM: DISABLEDXMAXIMIZEDWINDOWEDMODE, WIN*/VISTA*/NT4 compatibility modes, 256COLOR/16BITCOLOR/640X480, DISABLETHEMES). RUNASADMIN, HIGHDPIAWARE and other flags are kept; old values are backed up and restored on revert.
- **0.22.0** (2026-12-10): New checks: THE FINALS game files NTFS-compressed (FILE_ATTRIBUTE_COMPRESSED on the exe and up to 40 .pak/.ucas/.utoc files), game on an external USB drive (`Get-PhysicalDisk` BusType).
- **0.21.0** (2026-12-10): New: TCP auto-tuning back to normal (`Get-NetTCPSetting -SettingName Internet` / `netsh int tcp set global autotuninglevel=`, old level backed up). RSS also turns on the system-wide switch (`Set-NetOffloadGlobalSetting -ReceiveSideScaling Enabled`) if it was off. New check: page file on an HDD while an SSD exists (`Win32_PageFileUsage`).
- **0.20.0** (2026-12-10): New checks: on dual-chiplet X3D CPUs (7900X3D, 7950X3D, 9900X3D, 9950X3D) the AMD 3D V-Cache Performance Optimizer service (`amd3dvcacheSvc`) must run and Xbox Game Bar must be installed; known FPS-costing apps (Wallpaper Engine, Lively Wallpaper, Overwolf) with the setting to change.
- **0.19.0** (2026-12-10): New hardware checks (read-only, nothing is changed): main monitor driven by the CPU's built-in graphics on a desktop with a graphics card (`EnumDisplayDevicesW` primary device), CPU `% Performance Limit` below 90 % (WMI `Win32_PerfFormattedData_Counters_ProcessorInformation`), NVIDIA PCIe link width below the card's maximum (`nvidia-smi --query-gpu=pcie.link.width.current,pcie.link.width.max`).
- **0.18.0** (2026-12-10): New PC check: apps using the graphics card in the background (WMI `Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine`, summed per app, shown from 3 %), with Close buttons. Windows parts, the game and anti-cheat are never listed.
- **0.17.0** (2026-12-10): New boosts: Less CPU reserved for background tasks (MMCSS `SystemResponsiveness` 20 -> 10; per-task MMCSS values untouched), Search indexing off (optional; `WSearch` service, restored as Automatic (Delayed Start)).
- **0.16.0** (2026-12-10): New option on the Boost tab: "Leave all Windows Defender settings untouched" (saved in `%APPDATA%\FloppaBoost\settings.json`; skips both Defender tweaks, also in Optimize the rest; already-applied ones stay revertible). New boosts: Receive Side Scaling on (physical adapters, `Enable-NetAdapterRss`, backup of which adapters were off), Hard disks never sleep when plugged in (optional), NTFS last-access timestamps off (optional, `fsutil behavior set disablelastaccess 1`, restart, old value backed up).
- **0.15.1** (2026-12-10): Fixed: "Windows power mode: Best performance" stayed "can be optimized" after applying. It now uses the Windows 11 power mode API (`PowerSetUserConfiguredACPowerMode`) and reads what Settings stores (`ActiveOverlayAcPowerScheme`), then verifies the result. New pre-game actions: Close buttons for RAM-heavy background apps (normal close, apps can save), and Free standby memory (`NtSetSystemInformation` MemoryPurgeStandbyList, like RAMMap's Empty Standby List).
- **0.15.0** (2026-12-10): Defender scheduled scans at low CPU priority with a 30 % average CPU target. Processor scheduling check/fix (Win32PrioritySeparation). RAM checks: single channel and XMP/EXPO probably off (read only, never touches the BIOS).
- **0.14.1** (2026-12-10): Fixed: checks and "Optimize the rest" could hang forever when a Windows tool never answered. Every tool now runs with a time limit (`src/run.rs`). Fixed: "Windows power mode: Best performance" showed as fixable on non-Balanced plans; Windows only has that slider on Balanced, so it now shows "not needed" there.
- **0.14.0** (2026-12-10): Widgets off (policy AllowNewsAndInterests), Edge Startup boost and background mode off (Edge policies), optional Store-app background limit (LetAppsRunInBackground). New check lists the apps using the most RAM, grouped by name, without opening any process.
- **0.13.0** (2026-12-10): New "Telemetry, ads and tracking" section with 9 tweaks checked against current Windows 11 24H2/25H2/26H2 documentation. The service and scheduled-task kinds back up the original start type and task state.
- **0.12.0** (2026-12-10): Network boosts: adapter sleep off (`Set-NetAdapterPowerManagement`), EEE / Green Ethernet off on wired adapters (`Set-NetAdapterAdvancedProperty`, only values the driver labels Disabled/Off), Wi-Fi power saving off. SSD TRIM on. New checks: pending Windows restart, CPU load at idle, RAM in use. Power settings that don't exist on a PC show as "not available".
- **0.11.0** (2026-12-10): Status checks and "Optimize the rest" run in the background (no freezing), with progress shown and controls locked meanwhile. "Optimize the rest" creates a Windows restore point first, once a day. Every change is logged to `%APPDATA%\FloppaBoost\history.log`, and the Overview shows the latest changes.
- **0.10.0** (2026-12-10): CPU boosts: power mode Best performance, processor boost mode Aggressive, energy performance preference 0 (P- and E-cores), core parking off. AMD dual-chiplet X3D detection skips Ultimate Performance and core parking there. CPU name/threads and on-battery checks. "Optimize the rest" re-checks after a power plan switch.
- **0.9.0** (2026-12-10): The Windows Update cleanup (DISM) shows live progress and elapsed time and runs last. Update checks every 30 minutes, plus a Check for updates button. Automatic restart only when no job is running. "Updated to" notice after an update.
- **0.8.0** (2026-12-10): Fixed: power settings that Windows hides (e.g. USB selective suspend) couldn't be read or changed; they now use `powercfg /qh`. New: Defender exclusion for THE FINALS and Easy Anti-Cheat (Embark recommends it; only exclusions Floppa Boost added are ever removed). New optional desktop tweaks: animations off, transparency off.
- **0.7.0** (2026-12-10): Self-update from floppaboost.pages.dev (hash-checked, automatic restart). Download page. `release.sh` added.
- **0.6.0** (2026-12-10): New **Clean up** tab (temp files, old Windows Update files through DISM, Delivery Optimization cache, error reports, old logs, thumbnail cache, optional crash dumps; sizes measured first, confirm before deleting). New optional Storage tweaks: Hibernation off (removes hiberfil.sys) and Storage Sense on.
- **0.5.1** (2026-12-10): Removed the in-game settings guide from THE FINALS tab.
- **0.5.0** (2026-12-10): New tweaks: Sticky/Filter/Toggle Keys pop-up off (applied live, your other accessibility settings stay), USB selective suspend off and PCI Express power saving off (plugged-in setting of the active power plan, old values backed up). All states are re-checked after a power plan change. Floppa Boost ships on its own (no other apps in the download).
- **0.4.0** (2026-12-10): THE FINALS is found again: the game's file layout changed to Discovery.exe, Discovery-d.exe and Discovery-e.exe, and the folder name is now read from Steam's manifest (no Windows user name needed). GPU and priority settings cover all game exe files. Memory Integrity, driver signing and kernel debugging are read from the kernel. RAM check added. Startup apps explain known entries (CSPVerifier, Discord, OneDrive...). Fixed copy and paste, and added a Paste button.
- **0.3.0** (2026-12-10): GPU scheduling state is now read from the graphics kernel. New **Waiting for restart** and **Not available on this PC** states. "Optimize the rest" never re-applies active or pending settings. Memory Integrity "on but not running yet" is detected. New PC checks: disk space and SSD/HDD, refresh rate, GPU driver age, page file. New optional above-normal priority for Discovery.exe (THE FINALS) through Image File Execution Options.
- **0.2.0** (2026-12-10): New **Overview** main page with a system check (already optimized before Floppa Boost / optimized by Floppa Boost / can be optimized). The Boost tab shows the same origin on every switch. Detection now follows Windows' real defaults (Game Mode, Game DVR, mouse, power throttling, Windows Update sharing). Any 100 % CPU power plan counts as optimized. Fixed a power plan GUID parser crash on German Windows. Game DVR impact lowered to Medium, since background recording is off by default.
- **0.1.0** (2026-12-10): First version.

## License

MIT, see [LICENSE](LICENSE). Floppa Boost is open source: every tweak, its registry key or command, and the research behind it are in this repository.
