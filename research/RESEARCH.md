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
