# Research notes: Floppa Boost (2026-12-10)

Sources and findings that decided what is in, and what is not in, Floppa Boost.

## THE FINALS anti-cheat requirements (most important)

- **Embark Help Center, "System Integrity Violation"** (last updated **2026-02-16**)
  https://id.embark.games/the-finals/support/faq/78-system-integrity-violation
  - **Required:** Core Isolation ON, **Memory Integrity ON**, Secure Boot ON "if available", Windows fully updated.
  - **Disallowed while playing:** virtual machines, NVIDIA Profile Inspector, auto clickers, scripting, AutoHotkey, Cheat Engine, "third-party tools that modify gameplay or hardware" (examples given: macro tools, **overclocking software**, injectors, **custom overlays**), and interfering applications that alter game files, memory or behavior.
  - Suggests disabling non-essential startup items (clean boot) to rule out interference. This is why Floppa Boost has a **Startup apps** tab.
  - Error codes: required security setting disabled = TFAVxx024 / TFAVxx027.
- **Secure Boot required** (updated 2025-07-18): https://id.embark.games/the-finals/support/faq/87-system-integrity-violation-secure-boot-required-error-codes-tfav0016-tfav0026
- **Elytra anti-cheat** (Embark's in-house anti-cheat, install FAQ updated 2026-07-31) needs Driver Signature Enforcement on and Kernel Debugging off:
  - https://id.embark.games/the-finals/support/faq/263-enabling-driver-signature-enforcement
  - https://id.embark.games/the-finals/support/faq/262-disabling-kernel-debugging
  - Background news: GamingOnLinux, 2026-08: https://gamingonlinux.com/2026/08/the-finals-will-be-adding-a-new-elytra-anti-cheat

**Consequence:** the most popular "Windows 11 FPS tweak", turning off Memory Integrity / VBS / Virtual Machine Platform (Microsoft's own 2022 gaming advice, about 3-7 % in some games), would stop THE FINALS from launching. **Floppa Boost does not include it** and instead *checks* that these settings are ON.

## THE FINALS facts

- Unreal Engine 5, DirectX 12 by default (`-dx11` launch option exists). Steam app id 2073850.
- Game exe (from an EAC launcher log): `<library>\steamapps\common\THE FINALS\Discovery\Binaries\Win64\Discovery.exe`.
- Config: `%LOCALAPPDATA%\Discovery\Saved\Config\WindowsClient\GameUserSettings.ini`. Floppa Boost does **not** edit it: in-game settings are safer to change in game.

## Tweaks included, and why

| Tweak | Where | Evidence |
|---|---|---|
| Game Mode | HKCU\Software\Microsoft\GameBar AutoGameModeEnabled / AllowAutoGameMode = 1 | Windows default feature, Microsoft guidance |
| Hardware-accelerated GPU scheduling | HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers HwSchMode = 2 (1 = off) | Lower latency; required for DLSS Frame Generation |
| Game DVR background recording off | HKCU\System\GameConfigStore GameDVR_Enabled = 0, HKCU\...\GameDVR AppCaptureEnabled = 0 | Constant capture costs GPU encode and disk |
| GPU preference for THE FINALS | HKCU\Software\Microsoft\DirectX\UserGpuPreferences `<exe path>` = "GpuPreference=2;" | Same as Settings > Display > Graphics |
| Optimizations for windowed games | same key, DirectXUserGlobalSettings `SwapEffectUpgradeEnable=1` | **DX10/11 only** (Microsoft support 5018297, DirectX blog 2022-02-16 / 2023-01-19). Does nothing for THE FINALS in DX12; kept for -dx11 and other games |
| Ultimate Performance plan | `powercfg /duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61`, renamed "Floppa Boost (Ultimate Performance)" | Removes power-state latency; revert switches back to the previous plan and deletes the copy |
| Power throttling off | HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling PowerThrottlingOff = 1 | Keeps background apps (voice chat, recording) off E-core throttling |
| Mouse acceleration off | HKCU\Control Panel\Mouse MouseSpeed/Threshold1/Threshold2 = 0, applied live with SPI_SETMOUSE | Desktop/menu consistency (THE FINALS aims with raw input) |
| Delivery Optimization uploads off | HKU\S-1-5-20\...\DeliveryOptimization\Settings DownloadMode = 0 | Same as the Settings toggle; frees upload bandwidth |
| Startup apps | Explorer\StartupApproved\Run / Run32 / StartupFolder (byte 0: 2 = on, 3 = off) | Exactly what Task Manager does; Embark suggests a clean startup |

Sources for the windowed-games and VRR registry format: ElevenForum tutorials (Shawn Brink), Microsoft support 3f006843-2c7e-4ed0-9a5e-f9389e535952.

## Left out on purpose

- Memory Integrity / VBS / VMP off: **breaks THE FINALS** (see above).
- Process priority (IFEO PerfOptions), CPU affinity: these touch the game process; Embark flags "interfering applications".
- NVIDIA Profile Inspector style driver tweaks: explicitly banned.
- Nagle / TcpAckFrequency / NetworkThrottlingIndex: TCP only or placebo; THE FINALS uses UDP.
- MMCSS "Games" task priority: only affects apps that register with MMCSS; UE5 games don't.
- Debloat, services off, Defender off, telemetry scripts: risk of breaking Windows Update or the anti-cheat, no measured FPS gain.
- Anything BIOS (user rule: never change the BIOS).

## Windows defaults used for "already optimized" (v0.2.0)

- Game Mode: on by default in Windows 11, even if `AutoGameModeEnabled` doesn't exist.
- Delivery Optimization `DownloadMode`: default 1 = local network only. Only 2 (group) and 3 (internet) upload over the internet, so 0, 1, 99, 100 and missing count as fine.
- Game Bar "record what happened" (background recording) is off by default. Captures themselves (`AppCaptureEnabled`, `GameDVR_Enabled`) are on by default.
- Mouse: Windows default MouseSpeed 1 / Threshold1 6 / Threshold2 10 = acceleration on.
- Power plan: optimized if the active plan's minimum processor state (plugged in) is 100 % (`powercfg /query SCHEME_CURRENT SUB_PROCESSOR PROCTHROTTLEMIN`, works in every Windows language).
- HAGS: a missing `HwSchMode` is treated as off (the default depends on the GPU and driver).

## v0.3.0 research (2026-12-10)

### Real state instead of registry guesses (no restart for nothing)
- **GPU scheduling (HAGS):** `HwSchMode` often does **not exist by default**, so the registry can't tell if HAGS is on (Microsoft Q&A, 2022-11-22: https://learn.microsoft.com/en-gb/answers/questions/1099420/how-to-detect-if-enable-hardware-accelerated-gpu-s). Floppa Boost asks the graphics kernel instead: `D3DKMTQueryAdapterInfo` with `KMTQAITYPE_WDDM_2_9_CAPS` (74; bits 0-1 support state, bit 2 enabled) and a fallback to `KMTQAITYPE_WDDM_2_7_CAPS` (70; bit 0 supported, bit 1 enabled). Struct docs: https://ntdoc.m417z.com/d3dkmt_wddm_2_7_caps, https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3dkmdt/ns-d3dkmdt-d3dkmt_wddm_2_9_caps
  - enabled now: **On** (never re-applied)
  - registry says on, kernel says off: **Waiting for restart** (not re-applied either)
  - GPU without support: **Not available on this PC** (switch disabled)
- **Memory Integrity:** the registry value can be 1 while it's not running yet (waiting for a restart). Floppa Boost checks `Win32_DeviceGuard.SecurityServicesRunning` contains 2 (HVCI running).
- **Power throttling** has no runtime query, so a restart reminder is shown for the session after changing it.

### Free disk space
- Microsoft gives **no official number** (How-To Geek: https://www.howtogeek.com/324956/how-much-free-space-should-you-leave-on-your-windows-pc).
- Common SSD guidance: keep **10-15 % free** so garbage collection and TRIM keep write speed up (SlashGear: https://www.slashgear.com/2239238/minimum-free-space-to-leave-ssd/). Tech Guided: there's no universal "80 % full cliff", but you need absolute room for the biggest game update and temporary patch files: https://techguided.com/how-much-free-space-should-you-leave-on-a-gaming-ssd/
- Typical advice for the Windows drive: 50 GB+ for Windows updates and the page file (Steam forum consensus).
- **Floppa Boost rule:** OK = at least **50 GB and 15 %** free; LOW = at least 25 GB and 10 %; below that = FIX. Checked for the Windows drive and the drive THE FINALS is on. Also flags THE FINALS on an HDD (UE5 streams the map from disk).

### CPU priority for THE FINALS
- Game exe: `Discovery.exe` (EAC log: `ExecutablePath: Discovery/Binaries/Win64/Discovery.exe`).
- Anti-cheat-protected games block tools from changing the priority of the running process (access denied), e.g. Easy Anti-Cheat (Steam forum, Insurgency: Sandstorm).
- **Image File Execution Options PerfOptions** (`HKLM\...\Image File Execution Options\Discovery.exe\PerfOptions`, `CpuPriorityClass`) makes **Windows** apply the priority at process creation. Bitsum (Process Lasso docs): this works for anti-cheat-protected processes and "is not known to cause any alerts within anti-cheat systems": https://bitsum.com/apps/process-lasso/docs/rules/priorities/
- Values: 1 idle, 2 normal, 3 high, 5 below normal, 6 above normal.
- **Floppa Boost choice:** optional (not in "recommended"), **above normal (6)** only. High or Realtime can starve audio, voice chat and input threads and cause stutter, and gains are small without heavy background load. Embark doesn't mention priority on its anti-cheat page, so it stays opt-in.

### New read-only checks
- Main monitor refresh rate vs the highest it supports at the current resolution (`EnumDisplaySettingsW`): a 144/240 Hz monitor left at 60 Hz is very common.
- GPU driver version and date (display class registry key): older than 4 months = LOW, older than 9 months = FIX.
- Page file switched off (`PagingFiles` empty) = FIX: Unreal Engine games can crash without it.

## v0.4.0 research (2026-12-10)

### THE FINALS exe layout changed (why v0.1-0.3 didn't find the game)
Checked on the user's PC (Steam, default path `C:\Program Files (x86)\Steam\steamapps\common\The Finals`, build 27189843):
- `Discovery.exe` (19 MB) in the game's main folder
- `Discovery\Binaries\Win64\Discovery-d.exe` (294 MB) and `Discovery-e.exe` (253 MB)
- **no** `Discovery\Binaries\Win64\Discovery.exe` anymore (that was the 2023 layout from the EAC log)
- A THE FINALS crash report (Unreal Engine forum) shows `Discovery_d` loading D3D12Core, so `-d` is the DirectX 12 game: https://forums.unrealengine.com/t/the-finals-exception-failure/2686630
- Steam's `appmanifest_2073850.acf` has `"installdir" "The Finals"`, so detection now reads the folder name from Steam's manifest. The GPU preference and priority settings cover all three exe files.
- The Windows user name is not needed: Steam's library list has absolute paths.

### Memory Integrity detection
- Now read from the kernel: `NtQuerySystemInformation(SystemCodeIntegrityInformation = 103)`, flag `0x400` = HVCI running, `0x02` = test signing. Kernel debugger: class 35 (`SystemKernelDebuggerInformation`).
- On the user's PC THE FINALS starts with Memory Integrity reported off, so Embark's "required" (help page 2026-02-16) is not enforced for every player. Floppa Boost shows it as LOW with an explanation, not FIX.

### CSPVerifier (startup app on the user's PC)
- `C:\Users\<user>\AppData\Local\CSPVerifier\csp-verifier.exe`, version info: "CSGOPREMIER.com AC (CSP Verifier)", company CSGOPREMIER.com, Go program, Authenticode-signed through Microsoft ID Verified Code Signing, installed with an NSIS uninstaller. It's the anti-cheat client of the csgopremier.com CS:GO community platform and is only needed while playing there.

### In-game settings for THE FINALS (guides checked 2026-12-10)
- Hotspawn (2026), Dot Esports, GGRecon, Gfinity, positioniseverything (2026), NVIDIA (Reflex / DLSS 3 / RTXGI article). Consensus: Fullscreen, native resolution, V-Sync off, Reflex On (On + Boost only when GPU-bound), motion blur off, low shadows and effects, RTXGI static/low. DLSS mode varies by guide (DLAA to Performance), so the app says "Quality if you need FPS".

### Clipboard bug
- eframe was built with `default-features = false` and without the `clipboard` feature, so Ctrl+C / Ctrl+V did nothing (also Floppa Crosshair's "Copy code"). Fixed in Floppa Boost 0.4.0 and Floppa Crosshair 0.1.4, plus mouse-only Paste buttons through the Win32 clipboard.

## v0.5.0 research (2026-12-10)

### Added
- **Sticky / Filter / Toggle Keys pop-up off.** Microsoft's game developer docs ("Disabling Shortcut Keys in Games", https://msdn.microsoft.com/fi-fi/library/ee416808.aspx): using Shift as a game button can trigger the StickyKeys shortcut dialog. Registry equivalents: StickyKeys Flags 510 -> 506, Keyboard Response 126 -> 122, ToggleKeys 62 -> 58 (Microsoft Q&A). Floppa Boost uses `SystemParametersInfo` (SPI_GET/SETSTICKYKEYS 0x3A/0x3B, FILTERKEYS 0x32/0x33, TOGGLEKEYS 0x34/0x35) and only clears the HOTKEYACTIVE bit (0x4), so it works live and keeps every other accessibility setting.
- **USB selective suspend off (AC):** subgroup `2a737441-1930-4402-8d77-b2bebba308a3`, setting `48e6b7a6-50f5-4782-a5d4-53bb8f07e226`, index 0 = disabled (Plugable KB, MajorGeeks, Microsoft Q&A).
- **PCI Express Link State Power Management off (AC):** subgroup `501a4d13-42af-4429-9fd1-a8218c268e20`, setting `ee12f906-d277-404b-b6da-e5fa1a576df5`, index 0 = off (Plugable KB).
- Both power settings only change the plugged-in value of the active plan. The original value and plan are backed up, and detection reads `powercfg /query SCHEME_CURRENT` (language independent).

### Checked and not added
- **Variable refresh rate (VRROptimizeEnable):** only adds VRR to DirectX 11 full-screen games without native VRR (Microsoft / ElevenForum, Tom's Hardware). No effect on THE FINALS (DX12).
- Transparency/animation effects: tiny desktop GPU cost, no in-game effect.
- Network adapter power/interrupt tweaks: driver-specific, can break connections, no reliable gain.
- Global timer resolution, HPET, bcdedit: boot/kernel settings that THE FINALS' anti-cheat inspects.

## v0.6.0: clean up (2026-12-10)

- **Windows Update files:** `DISM /Online /Cleanup-Image /StartComponentCleanup` is Microsoft's supported way (the same as Disk Cleanup's "Windows Update Cleanup"). No `/ResetBase`, so recent updates stay uninstallable. Floppa Boost does NOT delete `SoftwareDistribution` by hand (that can break an update that is being installed).
- **Delivery Optimization cache:** `Delete-DeliveryOptimizationCache -Force` (Microsoft's DeliveryOptimization PowerShell module).
- **Temp:** %TEMP% and %SystemRoot%\Temp, files at least 1 day old only. Files in use are skipped (delete fails, gets counted as "left alone").
- **Safety in code:** `symlink_metadata` plus the reparse-point attribute check, so links and junctions are never followed. Folders are only removed when they are empty. Tested on a fake tree (age filter, name filter, link target untouched).
- **Excluded on purpose:** DirectX/NVIDIA/AMD/Steam shader caches (rebuilding them causes stutter in THE FINALS), Recycle Bin and Downloads (personal files), Windows.old (rollback), Prefetch (deleting slows app starts, a known myth).
- **Hibernation off:** `powercfg /hibernate off` deletes hiberfil.sys (up to about 40 % of RAM by default) and disables Fast Startup. Optional, desktops only; revert runs `powercfg /hibernate on` if it was on before.
- **Storage Sense:** `HKCU\...\StorageSense\Parameters\StoragePolicy` value `01` = 1.

## v0.8.0 (2026-12-10)
- **Hidden power settings:** USB selective suspend is hidden on many PCs (Microsoft Q&A 5547158), and `powercfg /query` doesn't list hidden settings, so v0.5-0.7 couldn't read or change it (seen on the user's PC: it stayed "can be optimized"). Fix: `powercfg /qh` (query including hidden settings).
- **Defender exclusion:** Embark Help Center "System Integrity Violation" (2026-02-16): "ensure you add THE FINALS and Easy Anti-Cheat to your antivirus exceptions list". Floppa Boost adds the game folder plus `%ProgramFiles(x86)%\EasyAntiCheat_EOS` / `EasyAntiCheat` if they exist (`Add-MpPreference -ExclusionPath`). It records exactly which paths it added and only removes those on revert; exclusions you set yourself are never touched.
- **Animations:** SPI_SETCLIENTAREAANIMATION (0x1043) and SPI_SETANIMATION (0x0049), same as Settings > Accessibility > Visual effects > Animation effects. Applied live.
- **Transparency:** `HKCU\...\Themes\Personalize\EnableTransparency` = 0.

## v0.10.0: CPU (2026-12-10)
- **PERFBOOSTMODE** (`be337238-0d82-4146-a960-4f3749d470c7`, hidden): Microsoft docs say Aggressive (2) selects the maximum boost performance, Enabled a target boost: https://learn.microsoft.com/windows-hardware/customize/power-settings/options-for-perf-state-engine-perfboostmode . Pureinfotech 2026: gaming systems generally benefit from Aggressive.
- **PERFEPP / PERFEPP1** (`36687f9e-...6863` / `...6864`): 0 programs the CPPC energy performance preference register to favor performance (Microsoft docs, options-for-perf-state-engine-perfenergypreference). PERFEPP1 is for efficiency class 1 cores (hybrid Intel). Settings missing on a CPU are ignored.
- **CPMINCORES** (`0cc5b647-c1df-4637-891a-dec35c318583`) = 100 % keeps all cores unparked.
- **Power mode overlay** "Best performance" `ded574b5-45a0-4f42-8737-46345c09c238` through powrprof `PowerSetActiveOverlayScheme` / `PowerGetEffectiveOverlayScheme`. Only works on Balanced; counts as done if the plan already keeps the CPU at 100 %.
- **AMD dual-CCD X3D** (7900X3D, 7950X3D, 9900X3D, 9950X3D): High/Ultimate performance pins the minimum processor state at 100 % and stops core parking, which AMD's driver uses to keep games on the V-Cache chiplet (WindowsForum / XDA, 2026-10). Floppa Boost marks Ultimate Performance and core parking as "not available" there and recommends Balanced + Best performance.
- **Not added:** Spectre/Meltdown mitigations off (real security risk), Win32PrioritySeparation (no consistent gain), processor idle disable / C-states (BIOS or heat, and PCGH 2026: no automatic FPS gain), HPET/timer tweaks (anti-cheat).

## v0.12.0: network, SSD, load checks (2026-12-10)
- **EEE:** Intel Ethernet user guide: waking from Low-Power Idle "may introduce a small amount of network latency" (https://edc.intel.com/content/www/us/en/design/products/ethernet/adapters-and-devices-user-guide/other-power-options). Intel support article 000093989 suggests disabling EEE as a fix. Dell KB 000134483 covers EEE / Green Ethernet. Floppa Boost only touches wired (802.3) adapters and only sets the raw value whose display value the driver itself calls Disabled/Off/Aus/Deaktiviert (from ValidDisplayValues/ValidRegistryValues), so it never guesses vendor values.
- **Adapter power management:** Microsoft Q&A 12573890: `Get-NetAdapterPowerManagement`, set `AllowComputerToTurnOffDevice = 'Disabled'`, then `Set-NetAdapterPowerManagement`. Only physical adapters that are connected; adapters reporting "Unsupported" are skipped.
- **Wi-Fi power saving:** power plan subgroup `19cbb8fa-5279-450e-9fac-8a3d5fedd0c1`, setting `12bbebe6-58d6-4636-95bb-3217ef867c1a` (0 = Maximum Performance). Shown as "not available" without Wi-Fi.
- **TRIM:** `fsutil behavior query DisableDeleteNotify`, 0 = TRIM on (Microsoft fsutil docs, TeamViewer, Pureinfotech). Windows enables it automatically in most cases; the app only fixes it if it's off.
- **Checks:** pending restart (`WindowsUpdate\Auto Update\RebootRequired`, `Component Based Servicing\RebootPending`), CPU load over 1.5 s via `GetSystemTimes`, RAM in use via `GlobalMemoryStatusEx.dwMemoryLoad`.
- **Not added:** Interrupt Moderation off, Flow Control, offloads, RSS queues: driver-specific and trade CPU load for latency, with mixed results (Intel community thread); TCP tweaks: THE FINALS uses UDP.

## v0.13.0: telemetry, ads, tracking (2026-12-10, checked for Windows 11 24H2 / 25H2 / 26H2)
- **AllowTelemetry** (`HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection`): still the official policy (DISA Windows 11 STIG 2026-05-19, V-253393). 0 = lowest level the edition allows; Home/Pro treat it as 1 "Required" (PDQ, updated 2026-03-23; MakeUseOf 2026-04-11). It greys out the Settings toggle ("managed by your organization").
- **DiagTrack** (Connected User Experiences and Telemetry): disabled + stopped (TheLinuxCode 2026 guide; Mundobytes, updated 2026-11-28). `dmwappushservice` is left alone (used by device management).
- **Scheduled tasks:** Microsoft Compatibility Appraiser runs CompatTelRunner.exe, known for CPU spikes (Mundobytes 2026). "Microsoft Compatibility Appraiser Exp" exists on 24H2+. Only tasks that exist are touched. State is read as a number (1 = Disabled), so it works in every Windows language.
- **Recall / Click to Do:** Microsoft Policy CSP WindowsAI (learn.microsoft.com/windows/client-management/mdm/policy-csp-windowsai): `AllowRecallEnablement` = 0 (24H2 with KB5055627+), `DisableAIDataAnalysis` = 1 (device and user), `DisableClickToDo` = 1. Registry key `SOFTWARE\Policies\Microsoft\Windows\WindowsAI`.
- **Ads:** ContentDeliveryManager values (ElevenForum "Disable Ads in Windows 11", Winaero, PDQ updated 2026-03-31): SilentInstalledAppsEnabled (still effective in 24H2/25H2, 26H2 on the same base: tippsling 2026), SubscribedContent-310093/338387/338388/338389/338393/353694/353696, SystemPaneSuggestionsEnabled, SoftLandingEnabled, RotatingLockScreenOverlayEnabled; Start_IrisRecommendations, Start_AccountNotifications, ShowSyncProviderNotifications.
- **Search:** `HKCU\Software\Policies\Microsoft\Windows\Explorer\DisableSearchBoxSuggestions` = 1 plus search highlights `IsDynamicSearchBoxEnabled` = 0 (optional).
- **Not touched:** Windows Update, Defender and SmartScreen (security, and Embark requires an up-to-date OS), dmwappushservice, Windows Error Reporting itself (only its upload queue task), hosts-file telemetry blocking (breaks updates and Store), Edge.

## v0.14.0: background RAM and CPU (2026-12-10)
- **Widgets:** Policy CSP NewsAndInterests/AllowNewsAndInterests, registry `SOFTWARE\Policies\Microsoft\Dsh\AllowNewsAndInterests` = 0 (Microsoft Learn; Windows 11 21H2 and later; CIS benchmark L1). Atera: Widgets.exe plus WebView2 children often use the low to mid hundreds of MB of RAM.
- **Edge:** Microsoft Edge policies `StartupBoostEnabled` = 0 and `BackgroundModeEnabled` = 0 under `SOFTWARE\Policies\Microsoft\Edge` (Microsoft Learn DeployEdge; CIS Edge benchmark L1).
- **Store apps:** `SOFTWARE\Policies\Microsoft\Windows\AppPrivacy\LetAppsRunInBackground` = 2 (Force Deny). Optional because those apps lose background notifications.
- **RAM check:** `Get-Process` grouped by name (data from the system process list, no process handle opened). Windows parts, the game (Discovery*) and the anti-cheat are excluded. Shows apps with 300 MB or more, top 6.

## v0.15.0 (2026-12-10)
- **Defender:** Microsoft Learn "Configure Microsoft Defender Antivirus scanning options": ScanAvgCPULoadFactor default 50, not a hard limit but guidance on average; manual scans ignore it. "Configure low CPU priority for scheduled scans" default Disabled (`EnableLowCpuPriority`). Floppa Boost sets 30 % + low priority (MakeTechEasier suggests not going below 15 %). Real-time protection untouched.
- **Processor scheduling:** `HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl\Win32PrioritySeparation`. The low 2 bits give the foreground boost: "Programs" (0x26, or Windows' default 2) has it, "Background services" (0x18) doesn't. The app only fixes "Background services"; it does not chase placebo values (0x28, 0x2A...).
- **RAM:** PCGH 2026: dual channel gave 28 % higher P1 (1 % low) FPS than single channel. Tom's Hardware / PC Gamer 2026: the gap depends on the game and CPU, biggest when CPU-limited, which fits THE FINALS. Check via `Win32_PhysicalMemory` (count, SMBIOSMemoryType 26 = DDR4 / 34 = DDR5, ConfiguredClockSpeed, Speed). XMP/EXPO "probably off" when DDR4 <= 2400 or DDR5 <= 4800 MT/s (JEDEC base speeds). Read-only: the BIOS is the user's decision.

## v0.15.1 (2026-12-10)
- **Power mode bug:** Windows 11 has a newer power mode API, `PowerSetUserConfiguredACPowerMode` / `PowerGetUserConfiguredACPowerMode` (powrprof, Windows 11+). Microsoft notes that power modes were previously called overlays. Settings stores the plugged-in mode in `HKLM\SYSTEM\CurrentControlSet\Control\Power\User\PowerSchemes\ActiveOverlayAcPowerScheme` (REG_SZ; ElevenForum): 00000000-... Balanced, ded574b5-45a0-4f42-8737-46345c09c238 Best performance, 961cc777-... Best power efficiency. The old `PowerGetEffectiveOverlayScheme` didn't reflect the change on the user's build. The fix reads the registry first, then the new API, then the old one, and verifies after setting.
- **Standby list:** `NtSetSystemInformation(SystemMemoryListInformation = 80, MemoryPurgeStandbyList = 4)` with SeProfileSingleProcessPrivilege, the same operation as Sysinternals RAMMap "Empty Standby List". Manual button only, no background timer (ISLC-style timers have no proven benefit with enough RAM).
- **Close app:** `taskkill /IM <name>.exe` without /F (graceful WM_CLOSE). Discovery*, EasyAntiCheat* and Elytra* are refused in code.

## v0.16.0 (2026-12-10)
- **Leave Defender untouched:** user option; Defender exclusion and Defender light scans report "Skipped" and are excluded from Optimize the rest unless a backup exists (then they can still be reverted).
- **RSS:** Microsoft Learn (Choosing a network adapter): RSS distributes network receive processing across multiple CPUs; cmdlets Get/Enable/Disable-NetAdapterRss. Intel KB 000006703 (reviewed 2025-02-12): without RSS all processing runs on a single processor. Windows default is on; the tweak only re-enables it on physical, connected adapters where a tool turned it off.
- **NTFS last access:** `fsutil behavior set disablelastaccess` 0 user-managed on, 1 user-managed off, 2 system-managed on (default since Win10 1803), 3 system-managed off (Citrix CTX338425, TenForums). System-managed mode already skips updates on volumes over 128 GB (Winaero), so the gain is small: optional. Restart needed.
- **HDD sleep:** power setting sub 0012ee47-9041-4b5d-9b77-535fba8b1442 / 6738e2c4-e8a5-4a42-b16a-e040e769756e (Turn off hard disk after), AC set to 0 = never; SSDs unaffected. Optional.

## v0.17.0 (2026-12-10)
- **MMCSS SystemResponsiveness:** Microsoft Learn (Multimedia Class Scheduler Service): `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\SystemResponsiveness` = percentage of CPU guaranteed to low-priority tasks; values are rounded up to multiples of 10 and 0 is treated as 10; default 20 (Windows Embedded 8 reference). Set to 10. Microsoft's MIDI KB (microsoft.github.io/MIDI, "MMCSS task settings") warns that tweaks to the per-task values under `Tasks` can stop MIDI apps from receiving input, while the SystemProfile values don't cause it, so Tasks are left alone. NetworkThrottlingIndex not changed (trades network vs playback, no game benefit shown).
- **WSearch:** optional, service disabled + stopped; Windows default start type is Automatic (Delayed Start), restored with `sc config WSearch start= delayed-auto`.
- **Auto HDR:** checked, not added. Microsoft documents it for SDR DX11/DX12 games and that it forces Optimizations for windowed games on; no Microsoft figure for an FPS cost.

## v0.18.0 (2026-12-10)
- **Background GPU usage:** Task Manager's per-process GPU column comes from the "GPU Engine" performance counters (instances named pid_<id>_luid_..._engtype_<type>). Counter paths are translated on German Windows, so Floppa Boost reads the same data through the WMI class `Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine` (class names are not translated), sampled twice 1 s apart. Read-only; Close uses the existing graceful `taskkill /IM` without /F.

## v0.19.0 (2026-12-10)
- **Monitor on the motherboard:** on a desktop with a graphics card, a monitor cable in the motherboard's video port makes the built-in graphics drive the screen; frames then take the slow route or the game runs on the weak GPU. Detected via the primary display device (DISPLAY_DEVICE_PRIMARY_DEVICE) being an integrated adapter (Intel UHD/HD/Iris/Arc Graphics, AMD Radeon Graphics without RX) while a GeForce / Radeon RX / Arc A-B card is installed. Laptops are skipped (hybrid graphics route through the iGPU by design).
- **CPU performance limit:** the "% Performance Limit" counter of Processor Information reports how far firmware power/thermal limits hold the CPU below its rated speed. Read via WMI (class names are not translated on German Windows), warning below 90 %. Advice only: cooling, charger, power boosts. Never BIOS changes.
- **PCIe lanes (NVIDIA):** nvidia-smi query fields pcie.link.width.current / pcie.link.width.max. Width (not generation) is used, because the link generation drops at idle to save power. Advice: top x16 slot, card fully seated.

## v0.20.0 (2026-12-10)
- **Dual-CCD X3D:** AMD's chipset driver installs the "AMD PPM Provisioning File Driver" and "AMD 3D V-Cache Performance Optimizer Driver"; its service `amd3dvcacheSvc` must run. The driver uses Windows Game Mode / Xbox Game Bar (KGL game list) to detect games; Game Bar must be installed and not disabled (TheFPSReview 7950X3D review, Guru3D review, Tom's Hardware 7000X3D install guide, VRChat wiki). Floppa Boost's Game DVR tweak only turns off captures, not Game Bar itself. Check runs only on dual-CCD X3D CPUs.
- **Known FPS-costing apps:** Wallpaper Engine (wallpaper32/64.exe; has built-in "pause when another app is fullscreen/focused" options), Lively Wallpaper, Overwolf. Detected via tasklist; advice only, no closing.

## v0.21.0 (2026-12-10)
- **TCP auto-tuning:** Windows default receive window auto-tuning level is Normal; old tweak guides set it to disabled/highlyrestricted, which caps TCP throughput (downloads, patches). Restores Normal only; levels: disabled, highlyrestricted, restricted, normal, experimental.
- **Global RSS:** `Get-/Set-NetOffloadGlobalSetting -ReceiveSideScaling` is the system-wide switch (same as `netsh int tcp set global rss=`); if it is off, per-adapter RSS has no effect.
- **Page file on HDD:** advice only; Floppa Boost never moves the page file itself.
- **Rejected this round:** Spectre/Meltdown mitigations off (security), processor idle disable (heat, no gain with HWP), BCD/timer tweaks (anti-cheat), driver profile edits (NVIDIA Profile Inspector banned by Embark).

## v0.22.0 (2026-12-10)
- **Compressed game files:** NTFS compression ("Compress this drive to save disk space" / folder Advanced attributes) sets FILE_ATTRIBUTE_COMPRESSED (0x800); every read is decompressed by the CPU. UE5 streams pak/IoStore (.ucas/.utoc) data during play, so this adds CPU work and stutter. Advice only; Floppa Boost doesn't uncompress (would take a long time and needs free space).
- **USB game drive:** Get-PhysicalDisk BusType USB; external drives are slower and can spin down/sleep. Advice: Steam "Move install folder".

## v0.23.0 (2026-12-10)
- **Compatibility flags:** the exe Properties > Compatibility tab writes to `HKCU` (or `HKLM` for all users) `Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers`, value name = full exe path, data = "~ FLAG FLAG". DISABLEDXMAXIMIZEDWINDOWEDMODE = "Disable fullscreen optimizations"; WIN7RTM/WIN8RTM etc. = compatibility mode. Microsoft's Optimizations for windowed games / flip model article explains that flip-model presentation reduces latency; fullscreen optimizations are how Windows gives borderless/fullscreen DX games flip-model behaviour. Only flags in the game folder are touched; RUNASADMIN and DPI flags stay.

## v0.24.0 (2026-12-10): WinToys comparison and Ryzen 5 7500F
- **WinToys Boost page** (Pureinfotech, Windows Central, Neowin changelogs): Ultimate Performance plan (have), visual settings (have: animations, transparency), gaming settings Game Mode / background recording / Superfetch (have Game Mode + Game DVR; added SysMain), windowed mode optimizations (have), search indexing (have), disable VBS (rejected: THE FINALS requires Memory Integrity), Windows Update control (rejected: security).
- **SysMain:** optional; benefit only on SSD + 16 GB+ RAM. Windows default start type Automatic, restored on revert.
- **Ryzen 5 7500F:** 6 cores, one CCD, no integrated graphics, AM5 (Zen 4). The X3D/two-chiplet rules don't apply, so Ultimate Performance and core parking off are fine. The big 7500F gains in tests (PCGH: up to 29 %) come from BIOS tuning (PBO, Curve Optimizer, RAM timings), which Floppa Boost never touches (user rule: never change the BIOS). Windows side: MSI notes chipset driver 7.01.08.129+ adds the AMD Application Compatibility Database driver, which together with a newer BIOS raised FPS in some games (Metro Exodus ~10 %, Far Cry 6 ~8 % on a 9950X3D). Added a chipset-driver version check.

## v0.25.0 (2026-12-10)
- **Background update bandwidth:** Microsoft Learn, Delivery Optimization reference: "Maximum background download bandwidth (percentage)", MDM `DOPercentageMaxBackgroundBandwidth`, supported from 1803, default 0 = dynamic adjustment. Registry key `SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization` (Policy CSP). Microsoft KB 4040227: bandwidth limits only apply to automatic (background) Delivery Optimization downloads. Set to 25 %; a value already between 1 and 50 counts as optimized.
- **Rejected:** Nagle off / TCPAckFrequency (THE FINALS uses UDP for gameplay), QoS "reserved bandwidth 20 %" (myth: Windows doesn't reserve it), network interrupt moderation off (more CPU interrupts for a latency gain only measurable on some NICs).

## v0.26.0 (2026-12-10)
- **PCIe lanes on AMD:** Windows exposes PCIe link data per device as DEVPKEY_PciDevice_CurrentLinkWidth / MaxLinkWidth (readable with Get-PnpDeviceProperty, vendor-independent). Radeon RX cards sit behind an on-card PCIe switch (upstream + downstream port, vendor 1002), so the GPU function reports the internal link; the upstream port carries the real slot link. The check uses the outermost device with the GPU's vendor id and ignores the CPU root port (AMD CPU = 1022), so cards that are x8 by design (e.g. RX 7600 XT) aren't flagged. Logic covered by unit tests (lane_tests in checks.rs).

## v0.27.0 (2026-12-10)
- **Location services:** Windows locates the PC mainly via nearby Wi-Fi networks, so location requests trigger Wi-Fi scans; scans briefly take the radio off-channel, a known cause of periodic ping spikes on Wi-Fi. Optional, only relevant on Wi-Fi. Same value the Settings > Privacy > Location switch writes (HKLM ConsentStore\location Value Allow/Deny).
- **Wi-Fi check:** NdisPhysicalMedium 9 = Native 802.11; hint only.
- **AMD Instant Replay:** AMD measured about 3-4 % FPS cost for ReLive recording (Guru3D, Crimson ReLive 2016 analysis). Not added as a toggle: the user records clips, and the Adrenalin registry layout for it isn't documented.

## v0.28.0 (2026-12-10)
- **Shader cache:** Microsoft (Q&A): the DirectX Shader Cache speeds up application load time and improves responsiveness, so keep it. Windows 11 treats it as temporary system data that Settings, Disk Cleanup and Storage Sense can remove; after deletion games recompile shaders and stutter until the cache is rebuilt. Disk Cleanup handlers live under `Explorer\VolumeCaches\<name>`; the `Autorun` DWORD decides whether a handler runs in automatic (unattended) cleanup such as the SilentCleanup maintenance task. Setting it to 0 for "D3D Shader Cache" keeps manual cleanup possible.
- **Rejected:** Microsoft Store auto-updates off (the working registry location differs between Home and Pro, stops app security fixes; network impact already covered by the 25 % background cap), Print Spooler off (no FPS effect).

## v0.29.0 (2026-12-10)
- **Graphics driver replaced by Windows Update:** AMD support article GPU-KB205: Windows may revert the AMD graphics driver version after AMD Software is installed; AMD's fix is System Properties (sysdm.cpl) > Hardware > Device Installation Settings = No, then reinstall AMD Software. That dialog maps to `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Device Metadata\PreventDeviceMetadataFromNetwork` (1 = No) and the older `DriverSearching\SearchOrderConfig` (0 = never from Windows Update); Floppa Boost sets both. Microsoft Q&A / AMD community reports say it doesn't stop every replacement, so it's optional and described as reducing, not eliminating, swaps. The stronger policy `ExcludeWUDriversInQualityUpdate` was not used: it blocks all driver updates via Windows Update and only applies on Pro and up.
- **More NIC power savers:** Realtek `PowerSavingMode`, `GigaLite` (link may drop to 500 Mbps), Intel `SipsEnabled` (System Idle Power Saver); handled like EEE (old value backed up, "Disabled" value read from the driver's own value list).

## v0.30.0 (2026-12-10)
- **Shader cache tweak removed:** on review (user question), Windows' D3D Shader Cache cleanup handler covers `%LOCALAPPDATA%\D3DSCache`; DX12 games on AMD store compiled shaders in the driver's own cache (`%LOCALAPPDATA%\AMD\DxcCache`), NVIDIA in `NVIDIA\DXCache`, which Windows cleanup doesn't touch. Benefit for THE FINALS therefore close to none; removed, original values restored on start.
- **USB 3 Link Power Management:** USB 3.0 defines link power states U0-U3 (Microsoft Learn, "USB 3.0 link power management mechanism"); the power plan setting (subgroup 2a737441-1930-4402-8d77-b2bebba308a3, setting d4e98f31-5ffe-4ce1-be31-1b38b384c009, hidden; Off = do not enable U1/U2) decides whether idle links enter U1/U2. Set to Off on AC.
- **SATA link power management:** Microsoft Learn "Link power management mode - HIPM/DIPM" (GUID 0b2d69d7-a2a1-449c-9680-f91c70521c60, hidden): 0 Active = link power management not used, 1 HIPM, 2 HIPM and DIPM. Set to Active on AC. Only AHCI/SATA devices.

## v0.31.0 (2026-12-10)
- **NVMe power states:** Microsoft Learn, "Power management for storage hardware devices - NVMe": StorNVMe uses Primary/Secondary NVMe Idle Timeout (d639518a-e56d-4345-8af2-b9f32fb26109 / d3d55efd-c1ff-424e-9dc3-441be7833010) to decide when the device is idle, and Primary/Secondary Power State Transition Latency Tolerance (fc95af4d-40e7-4b6d-835a-56d131dbc80e / dbc9e238-6de9-49e3-92cd-8c2b4946b472) to choose the deepest power state whose ENLAT+EXLAT fits the tolerance; higher tolerance = deeper states. The Performance scheme's AC default for both tolerances is 0 ms; Floppa Boost sets 0 ms on AC for the active plan.

## v0.32.0 (2026-12-10)
- **Throttle states:** Microsoft "Processor power policy on Windows": setting 3b04d4fd-1cc7-4f23-ab1c-d1337819c4bb, 0 Disabled = throttle states are not used, 1 Enabled = throttle states can be used. Set to Disabled on AC.
- **Device idle policy:** "Other power settings" subgroup fea3413e-7e05-4911-9a71-700331f1c294, setting 4faab71a-92e5-4726-b531-224559672d19: 0 Performance, 1 Power savings (selects conservation vs performance idle timeouts for devices). Set to Performance on AC; usually already the AC default, then shown as already optimized.
- **Wi-Fi roaming aggressiveness:** Intel "Roaming Aggressiveness" (1. Lowest … 5. Highest) controls how readily the card scans for and switches to another access point; scans take the radio off-channel briefly. Lowest is recommended for stationary PCs. Implemented driver-independently via the adapter's own ValidDisplayValues list; Unsupported when no Wi-Fi adapter offers such a property.

## v0.33.0 (2026-12-10)
- **DSCP marking:** Cisco "Enable DSCP QoS Tagging on Windows Machines" (Windows 10/11): Windows sends DSCP 0 unless an app marks its own traffic; for policy-based QoS to tag traffic add the DWORD/value "Do not use NLA" = 1 under HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\QoS and restart, then create a policy with DSCP 46 for the application. Microsoft Teams' own QoS guidance uses DSCP 46 (EF) for audio. New-NetQosPolicy (NetQos module) creates the same policy from PowerShell (-AppPathNameMatchCondition, -DSCPAction, -NetworkProfile All).
- Effect depends on the network: Wi-Fi WMM maps DSCP to access categories (EF lands in a higher-priority queue than best effort) and many routers' gaming/QoS modes honour DSCP; ISPs commonly reset DSCP on the internet path, so the benefit is on the local network under load. No change to the game process (OS packet marking only).

## v0.34.0 (2026-12-10)
- **Bug (user report):** New-NetQosPolicy rejects names containing \ ( ) / # * [ ]. The NLA value had already been set and backed up, so re-applying after the update works; revert still restores it.
- **Diagnostic tasks:** Power Efficiency Diagnostics\AnalyzeSystem (power-efficiency trace during maintenance), DiskDiagnostic\Microsoft-Windows-DiskDiagnosticDataCollector (disk diagnostic data for Microsoft), Application Experience\MareBackup (compatibility telemetry), Maps\MapsUpdateTask / MapsToastTask (offline maps). None are needed for updates, security or TRIM.
- **Rejected:** NTFS memoryusage 2 (Microsoft's fsutil docs warn it might reduce overall system performance), AMD driver registry edits (comparable to driver profile editors Embark bans).

## v0.35.0 (2026-12-10)
- **Maximum processor state:** Microsoft Learn "MaxPerformance" (PowerCfg PROCTHROTTLEMAX, PROCTHROTTLEMAX1): maximum processor performance state as a percentage, 0-100. A common "cooler laptop" tip sets 99 %, which disables turbo/boost on many CPUs; restored to 100 % on AC.
- **Maximum processor frequency:** PROCFREQMAX 75b0ae3f-bce0-45a7-8c89-c9611c25e100 (Microsoft Q&A powercfg output; Microsoft Learn "MaxFrequency" = maximum processor performance state in MHz); default 0 MHz = unlimited (TenForums). Set to 0 on AC; the second (…e101) is the class-1 core variant, ignored where missing.
- **System cooling policy:** 94d3a615-a899-4ac5-ae2b-e4d8f634367f, Active = increase fan speed before slowing the processor, Passive = slow the processor before increasing fan speed (TheWindowsClub processor power management). Set Active on AC.
- **User report:** "Policy name may not contain…" after 0.34.0 came from the still-running 0.33.0 (released exe checked: no bracketed policy names).

## v0.36.0 (2026-12-10)
- **PerfLatencyHint:** Microsoft Learn "PerfLatencyHint" (PowerCfg LATENCYHINTPERF, LATENCYHINTPERF1, hidden): processor performance in response to latency sensitivity hints, generated when an event preceding an expected latency-sensitive operation is detected; 0 = hints ignored, otherwise performance is raised system-wide to the given percentage. Set to 100 % on AC.
- **Not added:** LATENCYHINTUNPARK (core parking is already off; on dual-CCD X3D parking is intentionally left to AMD's driver). Windows 11 "Low Latency Profile" (hidden feature from KB5094126, June 2026): not officially switchable, only enabled through feature-store tools, aimed at short interactive bursts (Start menu, app launches) rather than games.

## v0.37.0 (2026-12-10)
- **Defender process exclusions:** Microsoft Learn "Configure exclusions for files opened by processes": files opened by an excluded process are not scanned wherever they are; the process itself is still scanned unless also file-excluded; they apply to always-on real-time protection. Full path recommended over image name so malware can't reuse the name. Trade-off (Microsoft exclusions overview): process exclusions also stop network protection and ASR rules from inspecting the process. Optional, full paths of Discovery*.exe in the detected game folder only.

## v0.38.0 (2026-12-10)
- **Checksum offloads:** Microsoft Learn "Using registry values to enable and disable task offloading" / "Enumeration keywords": standardized keywords *IPChecksumOffloadIPv4, *TCPChecksumOffloadIPv4/IPv6, *UDPChecksumOffloadIPv4/IPv6 (and grouped *TCPUDPChecksumOffloadIPv4/IPv6) with values 0 Disabled, 1 Tx Enabled, 2 Rx Enabled, 3 (Default) Rx & Tx Enabled. Offloading moves checksum work from the CPU to the NIC. Set to 3 (or the highest supported value). Large Send Offload left alone (TCP send only; THE FINALS gameplay is UDP).

## v0.39.0 (2026-12-10): 2026 Windows gaming features
- **Xbox Mode** (KB5083631, rolled out to PCs April/May 2026): full-screen controller-first shell replacing Explorer while active; Settings > Gaming > Xbox mode, Win+F11. LTT Labs (2026-06-14, Ryzen 5 9600X, 16 GB, RTX 5060 Ti) measured no FPS advantage over the desktop in Cyberpunk 2077, F1 24, Forza and Doom: The Dark Ages, and 600-1,200 MB less committed memory at idle. Blog claims of +23 % in CS2 are unverified. Not added: no gain on a 32 GB PC, and it's a UI mode rather than a setting.
- **Auto SR:** Copilot+ PCs / handhelds with NPU only (Ryzen 5 7500F has none). **Advanced Shader Delivery:** Microsoft Store / Xbox PC app games so far; Steam and Epic "expected soon".
- **Variable refresh rate (Windows):** Graphics > Advanced graphics settings; lets games without native VRR use the monitor's VRR (needs a VRR monitor and driver). Guides in 2026 still list VRR on among the settings that measurably help. Stored as VRROptimizeEnable in DirectXUserGlobalSettings.
- **Auto HDR:** tone-mapping pass per frame for SDR DX11/DX12 games; only active with Windows HDR on. ElevenForum documents AutoHDREnable in DirectXUserGlobalSettings. Optional off.

- **Correction (0.39.1):** THE FINALS has no native HDR; Steam community threads (Dec 2023, May 2024) say players force Windows Auto HDR on Discovery.exe. Auto HDR off is therefore a looks-vs-GPU-time choice for this game, kept optional.

- **VRR review (0.39.2, user question "bad for esports?"):** Blur Busters G-SYNC 101: above the VRR range with V-SYNC off, G-SYNC/FreeSync disengages, tearing begins and no frame delay is added; V-SYNC OFF with framerates far above refresh keeps the lowest input lag. The Windows VRR switch only applies to games without native VRR, so it has no effect on THE FINALS. Made optional.

## v0.40.0 (2026-12-10): comparison with other optimizers + THE FINALS fixes
- **WinUtil (Chris Titus, winutil.christitus.com, 2026):** Essential: restore point, Edge debloat, temp files, activity history, consumer features, GameDVR, hibernation, location tracking, storage sense, telemetry, Wi-Fi Sense, End Task, prefer IPv4, disk cleanup; Ultimate Performance plan. Advanced (caution): background apps, fullscreen optimizations off, IPv6/Teredo off, Copilot, notification tray, DNS, remove Edge/OneDrive/Store apps, classic context menu, display for performance, services to manual, svchost splitting (for <=12 GB RAM), Multiplane Overlay states. Floppa Boost covers all FPS-relevant items; not taken: fullscreen optimizations off (hurts DX12 flip model), IPv6/Teredo off (no FPS effect, can break Xbox networking), app removal (not performance), MPO off (MPO enables low-latency independent flip; only a flicker workaround), services to manual / svchost splitting (RAM savings irrelevant with 32 GB).
- **Winhance power optimizations (44 powercfg settings):** all FPS-relevant ones already in Floppa Boost except the graphics power settings (ATI PowerPlay, Intel Graphics Power Plan, switchable GPU preference, AMD power slider), added now. Not taken: Processor performance increase/decrease policy and thresholds (ignored in CPPC autonomous mode used by Ryzen 7000 on Windows 11, where EPP decides), video playback / battery / button settings (not gaming).
- **THE FINALS:** Embark Help Center "Troubleshooting Stuttering & Freezing Issues - PC" (last updated 2025-12-30): stutter/freezes can come from long shader compilation; fix = game closed, delete the GPU shader cache (NVIDIA %localappdata%\NVIDIA\DXCache, AMD %localappdata%\AMD\DxCache and AppData\LocalLow\AMD\DxCache, Intel %localappdata%\Intel\ShaderCache), skip files in use, then Disk Cleanup "DirectX Shader Cache"; first launch preloads shaders longer. Implemented as a one-click button (adds AMD DxcCache, AMD's DX12 cache). Other Embark advice (graphics settings, overlay, drivers) is in-game or already handled.

## v0.41.0 (2026-12-10): more optimizer comparison
- **AtlasOS performance tweaks** (Atlas-OS docs, playbook Configuration/tweaks/performance): Win32 priority separation and MMCSS (have), disabled Fault Tolerant Heap (added), NTFS optimization (last access: have, optional), disable paging executive (no measured gain), service host split (RAM only), Sleep Study off (modern-standby diagnostics, not active during play on desktops), automatic folder discovery (Explorer only).
- **Fault Tolerant Heap:** Microsoft Learn "Fault Tolerant Heap": FTH monitors crashes and applies heap mitigations per application; disable system-wide with REG_DWORD HKLM\Software\Microsoft\FTH\Enabled = 0 (restart required per vendor guidance). Raymond Chen (The Old New Thing, 2012-01-25): disabling globally doesn't undo past activations; delete the FaultTolerantHeap entry under AppCompatFlags\Layers\<exe> in HKLM and HKCU. ParaView developers report the FTH is much slower than the normal heap. Both parts implemented; the reset command `rundll32 fthsvc.dll,FthSysprepSpecialize` is not used (not reversible, not needed once FTH is off and the game's entry is removed).
- **valleyofdoom PC-Tuning** (evidence-oriented guide): its remaining Windows-side items are timer resolution, interrupt affinity / XHCI interrupt moderation, MSI mode and Spectre/VBS changes, all rejected earlier (anti-cheat, security, or tool-dependent hardware tweaks).

## v0.42.0 (2026-12-10): TrayTrigger comparison
- **TrayTrigger** (per-game Windows tuning tool, wiki updated Sep 2026) lists 33 performance tweaks. Already in Floppa Boost: AMD V-Cache optimizer, Auto HDR, GPU-heavy background apps, HVCI requirement, Delivery Optimization, diagnostic telemetry, fullscreen-optimization compatibility shims, Game Bar captures, mouse acceleration, Sticky/Filter/Toggle keys, driver swaps by Windows Update, foreground priority boost, HAGS, memory channels/EXPO info, windowed-game optimizations, restore points, Ultimate plan, windowed VRR, Game Mode, search indexing. Added: Windows visual effects performance mode. Not taken: MMCSS network throttling and Nagle (no effect on THE FINALS' UDP traffic), MPO off (flicker workaround, MPO helps latency), system timer resolution (per-process since Windows 10 2004; the game sets its own), NVIDIA shader cache size (NVIDIA driver setting), Intel APO (Intel only), Xbox Game Bar overlay off (no FPS effect; AMD X3D detection relies on Game Bar).
- **hellzerg Optimizer:** performance tab (visual effects, SuperFetch, network "optimization", services, telemetry, Copilot) contains nothing beyond the above.

## v0.43.0 (2026-12-10)
- **Interrupt moderation:** Microsoft "Tuning a Network Adapter for Network Subsystem Performance": consider interrupt moderation for CPU-bound workloads, weighing host CPU savings against latency (more interrupts = less latency). Standardized enumeration keyword *InterruptModeration (Microsoft Learn "Enumeration keywords"). A game client receives a few hundred packets per second, so the CPU cost of more interrupts is negligible; optional for players who want the lowest network latency. Earlier rejection revisited: the trade-off is documented and the cost on a gaming PC is small, so it's offered as an optional toggle rather than recommended.
- **Checked again, still rejected:** UDP receive offload (URO) off (no evidence of added delay for sparse game traffic), Ethernet flow control off (no measured benefit), CPPC autonomous mode off on Ryzen (firmware boost control is the tested default), kernel-mode hardware-enforced stack protection off (security feature, CET is hardware-accelerated on Zen 3+).

## v0.44.0 (2026-12-10): app performance
- A full status refresh used to run about 50 `powercfg /qh` processes and about 25 PowerShell processes one after another, and each tool wait polled every 50 ms. Now: PowerReadACValueIndex (powrprof.dll; returns the AC value index of a setting on a scheme) with PowerGetActiveScheme for the plan, powercfg only as fallback; 5 s query cache (cleared around every apply/revert) removes the duplicate "supported?" + "on?" queries; status checks spread over up to 8 threads; WaitForSingleObject on the child process handle. Idle behaviour was already event-driven (egui repaints only on input or when a background job reports).
- Not verified on real Windows (cross-compiled only); the powercfg fallback keeps the old behaviour whenever the API path fails.

## v0.45.0 (2026-12-10): code review
- Reviewed status/apply/revert paths and ran clippy (style warnings only). Bugs found and fixed are listed in the README changelog. Parser for `powercfg /qh` index lists and the restore helper are covered by standalone unit tests (English and German powercfg output, range-type settings, partial failures).
- Open point: the index meaning of "ATI PowerPlay Settings" could not be confirmed from a primary source (Winhance uses 2 = maximum performance); the boost now takes the highest index the driver itself lists instead of a fixed number.

## v0.46.0 (2026-12-10): overlap audit
- Scripted scan of all boosts for shared targets (registry root+path+name, power setting GUIDs, services, tasks, DirectXUserGlobalSettings keys): none shared. By design overlaps that stay: the Ultimate Performance plan already contains several of the individual power values (those then show "already optimized"); Fault Tolerant Heap off + the game's compatibility cleanup are two halves of one fix.
- UserPreferencesMask bits map to SPI codes as bit = (SPI_GET code - 0x1000) / 2. WinUtil's performance mask 90 12 03 80 10 differs from the default 9E 1E 07 80 12 in bits 1, 2, 3 (menu animation, combo box animation, list box smooth scrolling), 10, 11 (selection fade, tooltip animation), 18 (drop shadow) and 33 (client area animation). Bit 33 is what "No animations" sets via SPI_SETCLIENTAREAANIMATION, hence the conflict; visual effects now sets bits 1, 2, 3, 10, 11, 18 through their SPI calls and leaves 33 to "No animations".
- Self-updater reviewed: HTTPS only, file name restricted, SHA-256 and MZ check before the swap, rollback if the rename fails. No change needed.

## v0.47.0 (2026-12-10): Energy saver
- Microsoft Learn "Energy saver" (component guidelines): replaces battery saver on Windows 11 24H2 and later; users can set devices to always run energy saver when plugged in; while on, the power mode can't be changed, brightness drops, transparency is off, some scheduled tasks and background activity are held back; it trades performance for energy efficiency. Also available on desktop PCs without a battery (ElevenForum, builds 26020+).
- Registry (ElevenForum tutorial "Turn On or Off Energy Saver in Windows 11", Option Three / Seven): `HKLM\SYSTEM\CurrentControlSet\Control\Power\EnergySaverState` 1 = on, 2 = off (default); `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\whesvc\ECP_WhatIf` 0 = adaptive mode (hidden, builds 26200.5651+), 1 otherwise; policy "Enable Energy Saver to Always Be On": `HKLM\SOFTWARE\Policies\Microsoft\Power\EnergySaver\EnableEnergySaver` = 1, not configured = value absent.
- Not verified on the user's build 26300; values that don't exist count as Windows' default (off), so the boost shows "already optimized" there.

## v0.48.0 (2026-12-10): boosts that don't fit every PC
- **Insider builds vs telemetry boosts:** Microsoft Learn (windows-insider/data-settings): "To run Insider Preview builds, you must have optional data turned on." Microsoft Q&A (Aug 2026): with the AllowTelemetry policy set, Settings shows "Your organization prevents sending optional diagnostic data to Microsoft, which means you won't get Windows Insider builds." The user's build 26300 is an Insider build, so telemetry_level (AllowTelemetry policy) and diagtrack_off would stop new builds. Now skipped on Insider PCs; already-applied ones show a note and stay revertible.
- **Pairs reviewed:** Ultimate Performance plan vs Best performance power mode (the mode only exists on the Balanced plan; the plan is applied first in "Optimize the rest" and the mode then shows not available, by design; on dual-chiplet X3D the plan is skipped and the mode is used). Energy saver vs power mode (order fixed). Defender folder exclusion vs process exclusion (different scopes, complementary). Visual effects vs No animations (separated in 0.46). Search indexing off vs web search off, SysMain off vs Free standby memory, interrupt moderation off vs RSS / checksum offload: independent.
- **Wallpaper slideshow:** power setting "Desktop background settings > Slide show" (0d7dbae2-4294-402a-ba8e-26777e8488cd / 309dce9b-bef4-4119-9921-a851fb12f0f4): 0 Available, 1 Paused. Optional; only relevant with a slideshow background.

## v0.49.0 (2026-12-10): cleanup review
- Reviewed clean.rs: age filters, link/junction handling and the category list are as intended (no shader caches, Recycle Bin, Downloads, Windows.old or Prefetch). Bug: byte-offset string slicing in the DISM progress reader (see README). The same pattern was searched for in all source files; no other occurrence.

## v0.50.0 (2026-12-10): minimal desktop (user request)
- Solid black desktop and the remaining "Adjust for best performance" effects were requested by the user. A game in fullscreen / independent flip is not composited with the desktop, so no FPS effect is expected; the benefit is a wallpaper image less in graphics memory and no desktop redraw / accent recolour on picture changes. Implemented with the documented calls (SystemParametersInfo, SetSysColors), fully reversible.

## v0.51.0 (2026-12-10): valleyofdoom PC-Tuning, read section by section
Source: github.com/valleyofdoom/PC-Tuning, sections 11.x (post-install). Item by item:
- **Taken now:** device power-saving off for all devices (11.37: `MSPower_DeviceEnable` enable = false; the guide notes it must be re-run after re-plugging devices), Fast Startup off (registry option "disable fast startup": shutdown does not enter S5 and can cause issues), automatic Store app updates off (registry option, security-flagged, hence optional), 8.3 short names off (11.2 `fsutil 8dot3name set 1`, optional).
- **Already in Floppa Boost:** driver installation via Windows Update off, background apps off, transparency off, sticky keys, pointer acceleration, CEIP, activity feed, advertising id, cloud content, search suggestions, typing data, fault tolerant heap, widgets, telemetry, search indexing (WSearch), SysMain, hibernation, visual effects, Game Bar capture values, QoS "Do not use NLA", last-access updates, network adapter power saving.
- **Rejected, with the guide's own caveats:** Windows Update / Defender / automatic maintenance off and Spectre microcode removal (security), GameBarPresenceWriter and smartscreen.exe changes (need TrustedInstaller on protected files), HVCI / VBS off (THE FINALS requires them), CPU idle states off (guide: avoid with boost features or SMT), GlobalTimerResolutionRequests (guide's author recommends the per-process default), legacy flip / MPO off (DX11 exclusive-fullscreen topics), MSI mode, XHCI interrupt moderation, interrupt and process affinities, reserved CPU sets (per-hardware tuning with third-party tools, benchmark-only advice), write-cache buffer flushing off (data loss without backup power), memory compression off (no effect with 32 GB; SysMain off already covers it), RawMouseThrottleDuration (background windows only), exploit-mitigation removal (security, anti-cheat).
- djdallmann/GamingPCSetup research page: lists open questions (MMCSS keys such as NoLazyMode, NetworkThrottlingIndex, queue sizes) without measured conclusions, so nothing was taken from it.

## v0.52.0 (2026-12-10): optimizerDuck source, item by item
Source: github.com/itsfatduck/optimizerDuck, `Domain/Optimizations/Categories/*.cs` (read from a shallow clone).
- **Taken:** telemetry autologgers (their DisableAutoLogger: only Diagtrack-Listener and SQMLogger were taken; the project itself keeps DiagLog / WdiContextLog separate because stopping DiagLog breaks Task Manager's per-process network column).
- **Already in Floppa Boost:** background apps, Win32PrioritySeparation, SystemResponsiveness, accessibility hotkeys, NIC power saving, hibernation / fast startup, USB power saving, power plan, power throttling, Recall / Click to Do, telemetry, advertising, typing, activity history, location, delivery optimization, search indexing, Edge background, taskbar animations / transparency / Peek.
- **Rejected:** NoLazyMode / AlwaysOn / NetworkThrottlingIndex / MMCSS Games task values (the djdallmann research project lists these as unresolved or undocumented; Microsoft's MIDI team warns about per-task MMCSS edits), AMD / NVIDIA / Intel driver registry values such as EnableULPS, DisablePowerGating, DisableDynamicPstate (undocumented driver internals; ULPS only concerns secondary GPUs), Memory Integrity off (THE FINALS), service-host consolidation (RAM only), keyboard repeat rate and menu delay (feel, not FPS), 200+ service start types, preinstalled app removal, BitLocker auto-encryption, Explorer folder discovery, WebDAV limit.
- **Indexer brake:** ElevenForum "Turn On or Off Respect Power Settings when Indexing in Windows 11": with it on, the indexer backs off in battery saver, best power efficiency or game mode and when CPU use peaks above 80 % or disk use above 70 %; on = default; the Settings switch is gone in 24H2; registry `...\Windows Search\Gather\Windows\SystemIndex\RespectPowerModes`.
- **NIC buffers:** Microsoft Learn "Network adapter performance tuning": some adapters set receive buffers low to conserve memory; the low value results in dropped packets and decreased performance; for receive-intensive scenarios increase to the maximum. Intel: increase Receive / Transmit Descriptors (default 256, max 2048), uses more memory. A game client is not receive-intensive, hence optional.
- **Count and remaining categories:** 62 tweaks in total. AI and services categories read too: Recall / Click to Do are already covered; Copilot, Edge / Paint / Notepad AI policies are not FPS items; `WSAIFabricSvc` to Manual only matters on Copilot+ PCs (NPU), not on a Ryzen 5 7500F; Xbox, Bluetooth, print, biometrics, remote desktop and LAN sharing services are trigger-started or idle and removing them costs features, so none were taken.
- **2026 guide sweep (same day):** XDA, pcgamecheck, geekrewind, frozentweaks, optilag, perfgamer, a Patreon "PC Gaming: Optimized" guide: every item is either already in Floppa Boost (Game Mode, power mode, PowerThrottlingOff, SystemResponsiveness, Game DVR off, visual effects, startup apps) or in the rejected list (MMCSS Games task values, NetworkThrottlingIndex, MenuShowDelay). frozentweaks (updated 2026-11-22) lists registry cleaning as "No effect". Native NVMe driver feature-flag overrides (mentioned by puterdude, 2026-04-15, as patched or altered by Microsoft) are rejected: unsupported on client Windows, storage-stack risk, no FPS relevance.

## v0.53.0 (2026-12-10): Win11Debloat, ReviOS playbook, GamingPCSetup; one boost withdrawn
- **Withdrawn: RespectPowerModes (0.52.0).** User report the same day: "could not open SOFTWARE\Microsoft\Windows Search\Gather\Windows\SystemIndex (run as administrator?)" while running as admin. The Windows Search keys are not writable by administrators (protected key owner), and taking ownership of system keys is out of scope for a safe tool. Also pointless when the indexing service is off. Lesson: it was released without ever running on Windows. Removed; `restore_retired` drops leftover backup entries.
- **Raphire/Win11Debloat `Regfiles/`** (read from a shallow clone): taken `UseNexusForGameBarEnabled` (Disable_Game_Bar_Integration), `DisableCoInstallers`, `PreventDeviceMetadataFromNetwork`, `DisableWpbtExecution` (Disable_Device_Auto_App_Download). Not taken: redirecting the `ms-gamebar` protocol to systray.exe (hack on a system protocol handler), FeatureManagement override for Start WebView2 (undocumented feature flag), `NoAutoRebootWithLoggedOnUsers` (only applies to scheduled-install mode, Windows 11 uses active hours), `ToastEnabled` 0 (Do not disturb while gaming is already Windows' default), the rest is Explorer / taskbar layout.
- **WPBT:** winutil lists "Windows Platform Binary Table (WPBT) - Disable" under Essential Tweaks with the same value; persistence-info.github.io documents `DisableWpbtExecution` = 1 under `Control\Session Manager`; Microsoft's WPBT paper describes the mechanism (firmware ACPI table, binary run at every boot).
- **Co-installers:** BleepingComputer (2021, mirrored on privacy.com.sg): plugging in a Razer mouse makes Windows install the driver and Razer Synapse; `DisableCoInstallers` = 1 under `...\CurrentVersion\Device Installer` blocks that. winutil uses the same value in its "Razer Software Auto-Install - Disable" tweak. Tom's Guide: same issue with SteelSeries. Level1Techs forum: the Device Installation Settings "No" switch alone did not stop Razer / Logitech installers, hence both values.
- **meetrevision/playbook (ReviOS):** `MaintenanceDisabled` (Automatic Maintenance off) not taken: maintenance only starts when the PC is idle, and it carries TRIM and Defender scans. IFEO `Debugger` = taskkill for CompatTelRunner / DeviceCensus and IFEO priority classes for lsass / sihost / ctfmon not taken (hacks on system processes; the Compatibility Appraiser task is already off). `AITEnable` / `DisableInventory` redundant with the telemetry task boost. Its own multimedia.yml sets NetworkThrottlingIndex back to the default 10, citing GamingPCSetup. Boot `autochk` off, crash-control changes: not FPS.
- **djdallmann/GamingPCSetup:** WINSCHTASKS research: the automatic maintenance tasks that take the most time are `MemoryDiagnostic\RunFullMemoryDiagnostic` ("SYSTEM consuming 12-14% CPU"), the Windows Defender tasks and `Maintenance\WinSAT`. Taken as an optional boost (WinSAT + memory diagnostic; Defender tasks stay). Its PSDSC list is otherwise covered (Game DVR, power throttling, USB suspend, visual effects, background apps, delivery optimization) or feature removal (print, Bluetooth, Xbox services). "Disable GameMode" in that list is not followed (Microsoft and current guides: keep Game Mode on).
- **FR33THY Ultimate Windows Optimization Guide:** repository not reachable from the build environment (clone and API refused). Its video chapter list labels the last block (network adapter, HDCP, MPO, fullscreen optimizations) "ADVANCED (Placebo)" itself.
- **Chrome:** Chrome Enterprise policy `BackgroundModeEnabled` (0 = Chrome exits fully when the last window closes). Same idea as the existing Edge boost.
- **WER:** `HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting\Disabled` = 1 (Microsoft Learn, "WER Settings").

## v0.54.0 (2026-12-10): winscript, Sophia Script; background-worker priorities
- **flick9000/winscript `shared/scripts/tweaks.ts`** (about 150 scripts, read from a shallow clone): performance block = power plans, USB suspend, disk timeout, HAGS, Game Mode, Game Bar (`UseNexusForGameBarEnabled`, `ShowStartupPanel`, already taken in 0.53.0), Defender scan CPU limit, fast startup, hibernation, WPBT, background apps, windowed optimizations, mouse acceleration: all already in Floppa Boost. Not taken: MPO off, fullscreen-optimization flags, Core Isolation off, prefetch off, "manual services", DNS presets, Windows Update off.
- **farag2/Sophia-Script-for-Windows (Windows 11 module, about 150 functions):** mostly Explorer / taskbar / context-menu settings. Its curated scheduled-task list equals ours plus `StartupAppTask` ("Scans startup entries and raises notification") and `Autochk\Proxy` ("collects and uploads autochk SQM data"): both taken. `XBOXGameTips` = `ShowStartupPanel` (already taken).
- **IFEO PerfOptions for background workers:** value meanings as listed in the ReviOS playbook `ifeo.yml` (CpuPriorityClass 1 idle, 2 normal, 3 high, 5 below normal, 6 above normal; IoPriority 0 very low to 3 high). ReviOS applies it to SearchIndexer, ctfmon, fontdrvhost, lsass, sihost; Floppa Boost deliberately skips system-critical and interactive processes (lsass, sihost, ctfmon, dwm, csrss), Defender (MsMpEng, MpCmdRun) and everything of the game and its anti-cheat, and uses below normal / low instead of idle / very low so the workers are not starved. Untested on Windows as of release.
- **Audio ducking:** Microsoft Learn "Default Ducking Experience": default attenuation 80 %, user can disable it on the Communications tab; registry `UserDuckingPreference` 0 mute, 1 = 80 %, 2 = 50 %, 3 = do nothing (ElevenForum tutorial, Microsoft archive blog). Not an FPS item.
- **Dynamic Lighting:** `HKCU\Software\Microsoft\Lighting\AmbientLightingEnabled` 1 on / 0 off (geekrewind, 2026); Microsoft support: Windows controls HID LampArray devices from Settings.
- **Autologgers:** remaining six from optimizerDuck's DisableAutoLogger list; DiagLog and WdiContextLog stay on (Task Manager network column).
- **Checked and not taken:** UDP Receive Segment Coalescing Offload (new in Windows 11 24H2, Microsoft Learn): no evidence of harm for games found, left at default. Defender exclusion for GPU shader-cache folders: redundant, the user-mode driver writes the cache inside the game process, which the optional process exclusion already covers; and user-writable folder exclusions weaken protection. Application prelaunch / page combining off (MMAgent): RAM only, irrelevant with 32 GB. NIC flow control off: no vendor or Microsoft recommendation found.
- **BitLocker / device encryption (information only, not automated):** Tom's Hardware (2023): software BitLocker cost up to 45 % random write and about 20 % random read performance (Neowin's summary: Samsung 990 Pro, 21 % fewer 4K QD1 random read IOPS, 46 % random write); Windows 11 24H2 enables device encryption on clean installs. Turning it off removes data protection, so Floppa Boost does not do it.

## v0.55.0 (2026-12-10): scope rule, refresh rate
- **Scope rule (user feedback 2026-12-10):** only settings that affect performance (FPS, frame times, latency, background load). The audio ducking switch from 0.54.0 was a comfort setting and was removed the same day.
- **Refresh rate:** a monitor left at 60 Hz shows at most 60 frames per second whatever the game renders; FR33THY's guide has it as its own step ("Put your monitor to MAX refresh rate"). Implementation follows what Windows Settings does (trial, confirm, revert). The trial is not written to the registry, so a restart also undoes it.
- **Launcher helpers:** same IFEO mechanism as 0.54.0, limited to the launchers' web helpers; browsers and voice apps are deliberately not included (video playback and voice quality would suffer).

## v0.56.0 (2026-12-10): AMD driver settings via ADLX
- **Why now:** the earlier rule "no AMD driver registry values" stays; ADLX is AMD's documented SDK for exactly these switches (github.com/GPUOpen-LibrariesAndSDKs/ADLX, MIT licensed headers), the same settings as AMD Software > Gaming > Graphics.
- **Read from the SDK headers (SDK 2.0.0.125, C declarations):** `ADLXInitialize(version, IADLXSystem**)`, `ADLXQueryFullVersion`, `ADLXTerminate`; `IADLXSystem` slots GetGPUs 1, Get3DSettingsServices 7; `IADLXGPUList` Begin 5, End 6, At_GPUList 11; `IADLX3DSettingsServices` GetAntiLag 3, GetChill 4, GetEnhancedSync 7, GetWaitForVerticalRefresh 8, GetFrameRateTargetControl 9; per setting IsSupported 3, IsEnabled 4 and SetEnabled 5 (Anti-Lag, Enhanced Sync), 8 (Chill), 7 (FRTC); V-Sync GetMode 5, SetMode 6 with modes 0 always off, 1 off unless app specifies, 2 on unless app specifies, 3 always on.
- **Safety design:** helper process (a fault in the driver interface cannot take the app down; a timeout of 15 s ends a hung helper), DLL loaded with `LOAD_LIBRARY_SEARCH_SYSTEM32`, `set` accepts only the five known names and value ranges, nothing from the GPU tuning interfaces is referenced.
- **Not taken from ADLX:** AMD Fluid Motion Frames and Radeon Super Resolution (image-quality / latency trade-offs the player should pick in AMD Software), Radeon Boost (dynamic resolution, game-specific), tessellation / anisotropic / anti-aliasing overrides (driver overrides that change the picture; Embark bans driver tools that alter rendering for advantage, so Floppa Boost leaves rendering alone), GPU tuning.
- **Status:** compiled, not run. Wine 9.0 in the build environment aborts on start ("free(): invalid pointer") even for `cmd /c echo`, so the helper could not be exercised here. First real run is on the user's PC.

## v0.57.0 (2026-12-10): AMD driver boosts withdrawn
- **Rule from the user (2026-12-10): do not touch AMD drivers.** This covers driver settings through any route, including AMD's official ADLX interface, and reading them. It extends the earlier rule (no driver registry values). The 0.56.0 boosts (Chill, V-Sync mode, FRTC, Enhanced Sync, Anti-Lag) are removed; the planned additions (Smart Access Memory, Fluid Motion Frames, quality overrides) were not built.
- What 0.56.0 did on a PC: read the five settings on every status check; changed one only when its boost was switched on or "Optimize the rest" applied the two recommended ones (Chill off, V-Sync "off unless application specifies", both AMD defaults). 0.57.0 restores any changed value from the backup once.
- Still in the app and driver-adjacent, flagged to the user for a decision: "Graphics card power settings at maximum" (Windows power-plan values that the graphics driver registers), "Keep the graphics driver" (stops Windows Update from replacing it), and the "Clear shader caches" button.

## v0.58.0 (2026-12-10): HoneCtrl, Ancel, Batlez, PC-Optimization-Hub; program services
- **auraside/HoneCtrl, ancel1x/Ancels-Performance-Batch, Batlez/Batlez-Tweaks** (shallow clones, all `reg add` lines parsed: 2,489 distinct key/value pairs, 1,790 with value names Floppa Boost does not use; the 150 used by at least two packs were read one by one). Result: nothing new that is safe and effective. The shared items are: Defender real-time protection / SmartScreen / VBS switched off, Spectre mitigation overrides (`FeatureSettingsOverride`), MMCSS Games task values and `NetworkThrottlingIndex`, `CoalescingTimerInterval` written to seven keys, `GameDVR_FSEBehaviorMode` flags, Tcpip `Tcp1323Opts` / `TcpMaxDupAcks` / `DefaultTTL` / ServiceProvider priorities (XP-era, TCP only), `ResourcePolicyStore` caps, `MouseDataQueueSize` / `KeyboardDataQueueSize`, NVIDIA `RmGpsPsEnablePerCpuCoreDpc` and other driver values, `MaintenanceDisabled`, `TdrDelay`, MSI mode and interrupt priorities per device, keyboard repeat and menu delay. All already on the rejected list (unsafe for THE FINALS' anti-cheat requirements, security reductions, undocumented, or no measurable effect); undocumented `EnergyEstimationEnabled` / `EventProcessorEnabled` not taken either.
- **BoringBoredom/PC-Optimization-Hub:** its Windows section links the three guides already compared (Calypto, GamingPCSetup, PC-Tuning) and gives one general rule: "disable everything you don't explicitly need and avoid installing unnecessary and bloated drivers (included in, e.g., Realtek audio or gaming peripheral software)". That is the remaining lever, and it is specific to each PC: installed programs' background services.
- **Program services section:** follows that rule. Scope limits: only services whose file is outside `%SystemRoot%` (Windows and driver-store services are out), plus Nahimic by name; skip list for AMD (user rule), NVIDIA, Intel, Realtek, Microsoft, security software and anti-cheat; switch = Manual, never Disabled and never stopped, so the owning program can still start its service.

## v0.59.0 (2026-12-10): user report from an NVIDIA PC
- **Report:** "66 of 90 Windows gaming settings active", "Optimize the rest (2)", banner "Restart your PC to finish some changes" still shown after restarting as admin. The tiles showed no "waiting for restart" count, so the banner came from the Memory Integrity rule (switched on in the registry, `HypervisorEnforcedCodeIntegrity\Enabled` = 1, but the kernel's code-integrity options had no HVCI bit), which a restart can't fix when virtualization is off in the BIOS, the hypervisor launch is off, or a driver blocks it. The 24 open items were mostly optional boosts, which "Optimize the rest" never applies by design, but the bar counted them.
- **Restart detection:** `GetTickCount64` includes time spent in sleep and hibernation (Microsoft Learn, QueryUnbiasedInterruptTime remarks), so "now minus tick count" stays the same across a Fast Startup shutdown and only changes on a real restart.
- **Virtualization checks:** CPUID leaf 1 ECX bit 31 = hypervisor present; `IsProcessorFeaturePresent(PF_VIRT_FIRMWARE_ENABLED = 21)` = virtualization enabled in firmware (only read when no hypervisor runs). `hypervisorlaunchtype` read from `bcdedit /enum {current}`, element names are not translated.
- **Store app startup tasks:** `HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\<package family>\<task id>\State`, values as in the WinRT StartupTaskState enum (0 Disabled, 1 DisabledByUser, 2 Enabled, 3 DisabledByPolicy, 4 EnabledByPolicy). Only 1 and 2 are listed, so the app never switches on a task that an app didn't ask for, and policy-managed tasks are left alone.
- **New toggles this round:** none. The Windows settings that are safe, documented and FPS-related are all in the app; the remaining time went into fixing why boosts got stuck and into the per-PC background load (Store app autostarts, program scheduled tasks). Checked and not added: Steam per-game overlay off (stored in Steam's localconfig.vdf, which Steam overwrites while running; editing it blind risks the user's Steam config), Steam "GPU accelerated rendering in web views" (`HKCU\Software\Valve\Steam\GPUAccelWebViewsV3`, trade-off: laggier Steam UI), more Microsoft diagnostic tasks such as Device Census (feeds Windows Update targeting; this PC uses Insider builds).

## v0.60.0 (2026-12-10)
- **Checked and not added:** audio enhancements off through `MMDevices\Audio\Render\{endpoint}\FxProperties` `{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},5` (PKEY_AudioEndpoint_Disable_SysFx): users report "access denied" with `reg add` as administrator on Windows 11 23H2, the same protected-key problem as the withdrawn indexer boost; the documented route is the Sound settings switch. Xbox mode / Full Screen Experience (2026): a launcher interface, LTT Labs found no FPS gain; Microsoft's 2026 scheduling and background tuning ships inside Windows 11 26H2 itself (build 26300 branch), nothing to switch.
- **Maximum performance preset:** no new settings, a one-click route to the optional boosts with a performance effect, shown with their cost before anything changes.

## v0.61.0 (2026-12-10)
- **Rule from the user (2026-12-10): no custom presets.** The "Maximum performance" button is gone; boosts are switched on one by one or through "Optimize the rest" (recommended only).
- **THE FINALS guides, December 2026** (riptweaks, games.gg, gamerstogether, hardware-blueprints, tier1settings, gamer-guides, techgadgetadvisor): the FPS advice is in-game (global illumination named as one of the heaviest settings, shadows / effects / post processing low, motion blur and lens distortion off, upscaler, Reflex on, V-Sync off) plus Windows basics already in Floppa Boost (power plan, Game Mode, HAGS, background apps, startup apps). Timer-resolution tools stay rejected (Elytra). Nothing Windows-side that is missing.

## v0.62.0 (2026-12-10, approved by the user)
- **Bluetooth Swift Pair listening off** (recommended): `HKCU\Software\Microsoft\Windows\CurrentVersion\Bluetooth\QuickPair` = 0 (ElevenForum tutorial "Enable or Disable Bluetooth Swift Pair in Windows 11"). Microsoft's Swift Pair hardware guide: discovery uses Bluetooth LE advertisements that Windows listens for, and "the faster a peripheral advertises; the less time Windows needs to listen. This helps with Bluetooth & Wi-Fi coexistence on the same radio." Off = no pairing pop-up; paired devices unaffected.
- **App inventory scanning off** (recommended): policy "Turn off Inventory Collector", `HKLM\SOFTWARE\Policies\Microsoft\Windows\AppCompat\DisableInventory` = 1 (also in the ReviOS playbook, app-compat.yml).
- **Program Compatibility Assistant off** (recommended, the user wants all four on): policy "Turn off Program Compatibility Assistant", `...\AppCompat\DisablePCA` = 1 (ReviOS; optimizerDuck disables the PcaSvc service for the same purpose).
- **Microsoft Office telemetry tasks off** (recommended, unavailable without Office): `\Microsoft\Office\OfficeTelemetryAgentLogOn2016`, `OfficeTelemetryAgentFallBack2016` (and the older names without 2016). Office updates untouched.
- **Checked and dropped this round:** Recommended Troubleshooting scanner task (Microsoft: Windows 11 uses it to fix certain critical problems automatically), NetTrace GatherNetworkInfo (runs only at sign-in, no effect while playing), clipboard "Suggested actions" (deprecated, Microsoft is removing it from Windows 11), Cross Device Resume (reported to keep running regardless of its policy; a few hundred MB of RAM, no FPS effect on 32 GB), Do Not Disturb while gaming (already on by default in Windows 11 and stored in CloudStore, not a simple value).

## v0.63.0 (2026-12-11, approved by the user)
- **Extra diagnostic logs and memory dumps not collected** (new, recommended): policies "Limit Diagnostic Log Collection" and "Limit Dump Collection" (`HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection\LimitDiagnosticLogCollection` / `LimitDumpCollection` = 1, DataCollection.admx, Windows 10 1903+ / Windows 11). CIS benchmarks: by default Microsoft may occasionally collect diagnostic logs and full or heap memory dumps when optional diagnostic data is sent; with the policies on, dumps are limited to kernel mini / user-mode triage dumps. No insider guard: the diagnostic data level is not changed, so Insider flighting keeps working, and Insider PCs (which must send optional data) are exactly where it applies.
- **Windows' background workers yield to the game** (extended): IFEO below-normal CPU / low I/O priority also for UsoClient.exe and WaaSMedicAgent.exe (Windows Update scan and repair agents), OfficeClickToRun.exe (Office update service), AdobeARM.exe, DropboxUpdate.exe, opera_autoupdate.exe, maintenanceservice.exe (Mozilla Maintenance Service). Same mechanism and limits as v0.54.0; Windows Update itself and Defender stay untouched.
- **Game launcher helpers yield to the game** (extended, optional): IFEO below-normal CPU also for EADesktop.exe (EA app), Battle.net.exe, upc.exe (Ubisoft Connect), "GalaxyClient Helper.exe" (GOG Galaxy). Voice apps (Discord) deliberately not included.
- **Checked and dropped:** NDIS packet coalescing off (only broadcast / multicast packets are coalesced, game traffic is unicast), "Disable OneSettings Downloads" (feature configuration for Insider builds), Downloaded Maps Manager to Manual (no effect while playing), more Microsoft scheduled tasks (family safety, media sharing, registry backup: no-ops on a normal gaming PC).

## Next release (waiting for the user's approval): Windows debloat round
The user widened the scope (2026-12-11): less-known Windows settings and unnecessary Windows features, not only FPS settings. Main source for services: Microsoft Learn, "Guidance on disabling system services on Windows Server with Desktop Experience" (the client services on Windows 11 are the same; the page gives startup type and "OK to disable" / "Do not disable" per service). Only services that **start automatically with every boot** are taken: a Manual or trigger-start service doesn't run unless something needs it, so switching it off gains nothing. Honest effect: each one frees a little RAM and start-up work; none of them is an FPS boost on its own.
- **Downloaded Maps Manager off** (`MapsBroker`, recommended): Automatic (delayed), Microsoft: "OK to disable" when no app relies on it (offline maps in the Maps app). Also in Chris Titus WinUtil's "Set services to Manual" list.
- **AutoPlay detection service off** (`ShellHWDetection`, optional): Automatic, Microsoft: "OK to disable". Only the AutoPlay pop-up for USB sticks and discs goes away; drives still mount.
- **Print Spooler off** (`Spooler`, optional): Automatic, Microsoft: "OK to disable if not a print server or a DC". Was on the rejected list in 0.51 for "no FPS effect"; taken now as optional debloat because the user asked for unused features. Printing including Microsoft Print to PDF stops until switched back; fewer Print Spooler security holes while off.
- **Mail, contacts and calendar sync service off** (`OneSyncSvc`, optional, restart): per-user service template, Automatic (delayed), Microsoft: "OK to disable". It syncs the old Mail and Calendar apps, which Microsoft replaced with the new Outlook. `sc config` refuses per-user templates on some builds, so the app falls back to the service's `Start` value in the registry (Microsoft Learn, "Per-user services in Windows": templates are disabled through the template's Start value).
- **Distributed Link Tracking service off** (`TrkWks`, optional): Automatic, Microsoft: "No guidance". It keeps shortcuts to files that moved between NTFS volumes across a network working (office networks); the shell resolves local moved shortcuts itself.
- **Service backup:** switching back now restores "Automatic (delayed start)" exactly (DelayedAutostart = 1 is remembered as its own backup value).
- **Start search** (extended, optional boost "Bing web results in Start search off"): also "Cloud content search" off for Microsoft and work accounts, `HKCU\Software\Microsoft\Windows\CurrentVersion\SearchSettings` `IsMSACloudSearchEnabled` = 0 and `IsAADCloudSearchEnabled` = 0 (Settings > Privacy & security > Search permissions; ElevenForum tutorial "Turn On or Off Cloud Content Search in Windows 11").
- **Checked and not added:** IP Helper (Teredo / IPv6 transition, used by Xbox networking), Connected Devices Platform (Bluetooth, Phone Link, Nearby sharing), Windows Push Notifications (Microsoft: needed for notifications), Diagnostic Policy Service and Data Usage (network troubleshooting, metered connections), Windows Insider Service (this PC runs Insider builds), Touch Keyboard and Windows Error Reporting services (Microsoft: "Do not disable"), Xbox services (Game Bar, game saves). Optional Windows features (DISM) and preinstalled Store apps: they don't run in the background, so removing them frees disk space only, and reinstalling is manual; not added as toggles. Memory page combining and app prelaunch (MMAgent): page combining is already off on Windows client editions, and prelaunch depends on SysMain, which has its own toggle.
