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
