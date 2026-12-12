# THE FINALS settings file research (GameUserSettings.ini)

File: `%LOCALAPPDATA%\Discovery\Saved\Config\WindowsClient\GameUserSettings.ini` (the owner's PC has only `WindowsClient`; `WindowsGDKClient` is the Xbox/Microsoft Store build).
Floppa Boost edits it with the game closed or running (src/finals_settings.rs); the game reads it only at start, so changes apply on the next start. While the game runs, the file is locked (read-only) after saving so the game can't overwrite it when it closes. Never Engine.ini, never the running game.

## Checked 2026-12-12 (only sources from 2026 counted as current)

| Setting | Where | In the menu? | Status |
|---|---|---|---|
| `sg.LandscapeQuality` | `[ScalabilityGroups]` | no | was 3 (Epic) on the owner's PC; 0 = Low in the comp settings |
| `sg.ShadingQuality` | `[ScalabilityGroups]` | no | already 0 |
| `bViewAccelerationEnabled=False` | `[/script/engine.inputsettings]` | no | posted in Steam threads in Aug 2026 and S11; one reply says it only matters for controller. Offered, not in the comp defaults unless the owner wants it |
| `bRawInputEnabled=True` | `[/script/engine.inputsettings]` | no | one Steam post from Mar 2026, no confirmations. Offered, marked "community report" |
| `bEnableMouseSmoothing=False` | `[/script/engine.inputsettings]` | no | already False on the owner's PC |
| `bAntiLag2Enabled` | Embark section | yes (AMD Anti-Lag 2) | menu setting |
| `MotionBlurScale` | Embark section | strength only | does nothing while `MotionBlurMode=Off`; 0 in the comp settings |
| `AudioQualityLevel` | Embark section | no | already 0 |

## Not possible / not done
- Below "Low": Unreal clamps each scalability group to its defined levels (0 = Low is the floor). Lower-than-Low tricks are console variables in Engine.ini / DeviceProfiles.ini.
- Engine.ini: community reports say THE FINALS ignores Engine.ini commands (r/MotionClarity, Nov 2024; older Steam threads disagree for early seasons). Embark's integrity rules flag programs that alter the game's files, memory or behaviour. Floppa Boost doesn't write it.
- Upscaler method/mode tokens (TSR, FSR modes): exact accepted values not documented; left to the game's menu.
- Field of View, sensitivity: not in this file.
- Old configs (closed beta / playtest gists 2023 with Engine.ini and DeviceProfiles.ini) are outdated and not used.

## Game folders: what can be deleted (checked on the owner's PC 2026-12-12)
`%LOCALAPPDATA%\Discovery\Saved`:
- `Crashes\UECC-Windows-*` — 48 crash folders, 8-19 MB each (memory dump, crash context, a copy of GameUserSettings.ini). Deleted by Clean up (older than 2 days).
- `Config\CrashReportClient\UECC-Windows-*` — 15 tiny crash reporter folders. Added to Clean up in 0.82.0.
- `Logs` — game logs, in Clean up.
- Kept: `SaveGames\*.sav` (options, key bindings; the `_PreUpgrade` copies are the game's own backups, about 260 KB in all), `PersistentDownloadDir\UITextureDownloads` (~3 MB of menu pictures, downloaded again), `*.upipelinecache` / `*.ushaderprecache` (shader pipeline caches: deleting causes stutter).
- Install folder: nothing. Every file there is checked by the launcher and the anti-cheat; a missing file means a re-download or an integrity error.

## Crashes on the owner's PC
All recent crashes are `EXCEPTION_ACCESS_VIOLATION reading address 0xffffffffffffffff` in build discovery_12.07.x (UE 5.7.4). The crash reporter folders show crashes from 2026-12-10 08:48, before Floppa Boost's first change that day (15:51), and the same error is reported by other players (Steam thread, June 2026), so it is a game bug, not a boost.

## 2026-12-12, second pass
Searched again for 2026 sources on more GameUserSettings.ini keys (dynamic resolution, secondary resolution scale, performance overlay): only 2023 guides and other games turned up, nothing new and current. `bUseDynamicResolution` is already False on the owner's PC.

## 2026-12-12, third pass (only 2025-12 or newer counted)
- Embark's low-FPS advice (summarised by gamerstogether.cz, verified for the Season 12 launch on 20 Oct 2026, page updated 6 Dec 2026): Detailed performance overlay to find the cause, close background programs, lower shadows/textures/effects, watch temperatures, Fullscreen instead of Windowed/Borderless. The owner keeps Borderless (asked 2026-12-12: "dont change the window mode").
- Embark stutter FAQ (updated 2025-12-30): clear the driver shader caches (AMD DxCache in Local and LocalLow, NVIDIA DXCache, Intel ShaderCache) and the DirectX Shader Cache, once, with the game closed. Floppa Boost's THE FINALS tab already has this button.
- DirectX 11: ProtonDB reports from Nov 2026 say forcing D3D11 is clearly slower; the owner's file already uses D3D12 (`[D3DRHIPreference] bUseD3D12InGame=True`).
- Launch options (-threads, -dx11, -cl_forcepreload) only appear in 2024 guides: not used.
- Update 10.3.0 made FSR 4 the default upscaler; the owner uses FSR Quality.
- Result: no further file setting gives more FPS; the remaining levers are menu choices the owner already made.

## 2026-12-12, fourth pass: Season 12 patch notes
- 12.0.0 (20 Oct 2026): new destruction; less memory use by removing unused shader data; fewer hitches at team intros.
- 12.3.0 (12 Nov 2026): FSR 4.1.1, global illumination optimized, fixed severe stutter when a controller and keyboard are used at the same time, options update/save optimized. 12.3.1 (17 Nov): stutter fixes on the Steam version.
- 12.7.0 (10 Dec 2026): fewer hitches from mid-round loading of destructible settings and from pings; NVIDIA Reflex 2 Frame Warp (GeForce RTX only, not the owner's AMD card). No crash fixes or known issues listed.
- The owner's crashes (EXCEPTION_ACCESS_VIOLATION reading 0xffffffffffffffff, build discovery_12.07.x) began 2026-12-10 08:48, the day 12.7.0 came out, and before any Floppa Boost change that day.
- No new player-side setting in any Season 12 note.
