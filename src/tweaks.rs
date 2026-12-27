//! Every tweak: what it changes, how to detect it, and how to undo it exactly.
//! Before the first change, the original value is saved to %APPDATA%\FloppaBoost\backup.json,
//! so "off" always restores YOUR old value, not a guessed default.

use crate::reg::{self, Root, Val};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Impact {
    High,
    Medium,
    Low,
    /// no FPS effect expected: privacy, disk space, tidy-up or looks
    Minimal,
}

impl Impact {
    /// sort key: most impactful first
    pub fn rank(self) -> u8 {
        match self {
            Impact::High => 0,
            Impact::Medium => 1,
            Impact::Low => 2,
            Impact::Minimal => 3,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Impact::High => "High impact",
            Impact::Medium => "Medium impact",
            Impact::Low => "Small impact",
            Impact::Minimal => "No FPS effect",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// boosts that only concern THE FINALS (its exe, its traffic, its folders)
    Finals,
    Gaming,
    Power,
    Input,
    Network,
    Storage,
    Privacy,
    Features,
    Visual,
}

impl Category {
    pub fn title(self) -> &'static str {
        match self {
            Category::Finals => "THE FINALS",
            Category::Gaming => "Gaming and graphics",
            Category::Power => "Power and CPU",
            Category::Input => "Mouse and keyboard",
            Category::Network => "Network",
            Category::Storage => "Storage",
            Category::Privacy => "Telemetry, ads and background services",
            Category::Features => "Unused Windows features",
            Category::Visual => "Desktop look (optional)",
        }
    }
}

pub struct RegSet {
    pub root: Root,
    pub path: &'static str,
    pub name: &'static str,
    pub on: Val,
    /// used to switch off only if no backup exists (e.g. after a Windows reinstall)
    pub default_off: Val,
    /// what Windows does when the value doesn't exist (its built-in default)
    pub when_missing: Val,
}

pub enum Kind {
    Reg(Vec<RegSet>),
    /// one "Key=Value;" entry inside HKCU\Software\Microsoft\DirectX\UserGpuPreferences\DirectXUserGlobalSettings
    DxGlobal { key: &'static str, on: &'static str, off: &'static str },
    /// "High performance" GPU for THE FINALS (Windows Settings > Graphics)
    GpuPrefFinals,
    PowerPlan,
    /// one setting of the active power plan (plugged in): subgroup, setting, wanted index
    /// settings of the active power plan (plugged in): subgroup, settings, wanted index, Windows default
    PowerSetting { sub: &'static str, settings: &'static [&'static str], on: u32, default_off: u32 },
    /// Windows 11 power mode slider (Settings > Power): "Best performance"
    PowerModeBest,
    /// Sticky / Filter / Toggle Keys keyboard shortcuts (Shift 5x, hold right Shift, hold Num Lock)
    AccessKeys,
    /// hiberfil.sys (powercfg /h off|on)
    HibernateOff,
    /// Microsoft Defender exclusion for THE FINALS + Easy Anti-Cheat folders (Embark's recommendation)
    DefenderExclusion,
    /// window / menu animations (SPI_SETCLIENTAREAANIMATION + SPI_SETANIMATION)
    AnimationsOff,
    /// "Allow the computer to turn off this device" on physical network adapters
    NetPowerSaveOff,
    /// Energy-Efficient Ethernet / Green Ethernet on wired adapters
    EeeOff,
    /// SSD TRIM (fsutil DisableDeleteNotify)
    TrimOn,
    /// a Windows service set to Disabled and stopped (original start type backed up)
    ServiceOff(&'static str),
    /// scheduled tasks disabled: (task path, task name)
    TasksOff(&'static [(&'static str, &'static str)]),
    /// Microsoft Defender scheduled scans: low CPU priority + lower average CPU limit
    DefenderLight,
    /// Receive Side Scaling on for physical adapters that support it
    RssOn,
    /// NTFS last access time updates off (fsutil disablelastaccess)
    LastAccessOff,
    /// TCP receive window auto-tuning back to Windows' default (normal)
    TcpAutotune,
    /// remove old compatibility-mode flags from THE FINALS' exes
    CompatClean,
    /// Wi-Fi adapter roaming aggressiveness / sensitivity to its lowest value
    WifiRoamLow,
    /// Wi-Fi driver: MIMO power save mode "No SMPS" (all antennas stay awake)
    WifiMimoNoSmps,
    /// Wi-Fi driver: preferred band 6 GHz, else 5 GHz
    WifiFastBand,
    /// Policy-based QoS: THE FINALS' traffic marked DSCP 46 (Expedited Forwarding)
    QosFinals,
    /// Defender process exclusion (full paths) for THE FINALS' exes
    DefenderProcess,
    /// IP/TCP/UDP checksum offloads back to Rx & Tx Enabled
    ChecksumOn,
    /// several power settings from different subgroups: (subgroup, setting, AC value)
    PowerMulti(&'static [(&'static str, &'static str, u32)]),
    /// standardized *InterruptModeration keyword set to Disabled on physical adapters
    IntModOff,
    /// Memory Manager agent feature off (Disable-MMAgent -MemoryCompression / -PageCombining)
    MmAgentOff(&'static str),
    /// standardized *FlowControl keyword set to Disabled on physical adapters
    FlowControlOff,
    /// TCP large send offload (standardized *LsoV1IPv4 / *LsoV2IPv4 / *LsoV2IPv6) off on connected adapters
    LsoOff,
    /// adapter packet coalescing off (*PacketCoalescing = 0)
    PacketCoalescingOff,
    /// Steam overlay off for THE FINALS only (localconfig.vdf, OverlayAppEnable 0)
    SteamOverlayFinals,
    /// standardized *NumRssQueues set to the largest value the driver offers
    RssQueuesMax,
    /// UDP Receive Segment Coalescing Offload off (netsh int udp set global uro=disabled, Windows 11 24H2+)
    UroOff,
    /// Receive Side Scaling base CPU moved off core 0 (Set-NetAdapterRss -BaseProcessorNumber)
    RssBaseCpu(u32),
    /// Receive Segment Coalescing (TCP) off on physical adapters (Disable-NetAdapterRsc)
    RscOff,
    /// desktop visual effects off (live, via SystemParametersInfo) + Explorer effect values
    VisualFx,
    /// the remaining effects: menu / tooltip fade, cursor shadow, font smoothing, thumbnails
    VisualMin,
    /// no wallpaper, solid black desktop background
    BlackDesktop,
    /// "Allow the computer to turn off this device to save power" off for every device except network adapters
    DevicePowerOff,
    /// *ReceiveBuffers / *TransmitBuffers at the driver's maximum
    NicBuffersMax,
    /// pen handwriting recognition (Language.Handwriting capabilities + Microsoft.Ink.Handwriting packages)
    HandwritingOff,
    /// several services at once; only_auto: only the ones Windows starts automatically are switched off
    ServicesOff { names: &'static [&'static str], only_auto: bool },
    /// Windows optional features (DISM names) and capabilities (name prefixes, e.g. "WMIC~") to remove
    WinFeaturesOff { features: &'static [&'static str], caps: &'static [&'static str] },
    /// software BitLocker / device encryption on the system drive off (decrypts)
    BitLockerOff,
    /// Windows' reserved storage for updates off
    ReservedStorageOff,
}

pub struct Tweak {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub category: Category,
    pub impact: Impact,
    pub restart: bool,
    pub recommended: bool,
    pub kind: Kind,
    /// custom "is this already optimized?" check, when "equals the on value" is too strict
    pub detect: Option<fn() -> bool>,
}

fn d(v: u32) -> Val {
    Val::Dword(v)
}
fn s(v: &str) -> Val {
    Val::Str(v.into())
}

const DX_KEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";
const MOUSE: &str = r"Control Panel\Mouse";
const IFEO_D: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Discovery.exe\PerfOptions";
const IFEO_DD: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Discovery-d.exe\PerfOptions";
const IFEO_DE: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Discovery-e.exe\PerfOptions";

/// above normal (6) or high (3) already set on all game exe names counts as "priority already raised"
fn priority_set() -> bool {
    [IFEO_D, IFEO_DD, IFEO_DE].iter().all(|k| matches!(reg::read(Root::HKLM, k, "CpuPriorityClass"), Val::Dword(6) | Val::Dword(3)))
}

/// the boost list built once (for lookups that run every frame, like has())
fn all_cached() -> &'static [Tweak] {
    static ALL: std::sync::OnceLock<Vec<Tweak>> = std::sync::OnceLock::new();
    ALL.get_or_init(all)
}

pub fn all() -> Vec<Tweak> {
    vec![
        Tweak {
            id: "game_mode",
            name: "Game Mode",
            desc: "Windows gives the game priority and pauses Windows Update installs and driver installs while you play.",
            category: Category::Gaming,
            impact: Impact::High,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\GameBar", name: "AutoGameModeEnabled", on: d(1), default_off: d(0), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\GameBar", name: "AllowAutoGameMode", on: d(1), default_off: d(0), when_missing: d(1) },
            ]),
        },
        Tweak {
            id: "hags",
            name: "Hardware-accelerated GPU scheduling",
            desc: "Your graphics card manages its own memory and queue. Lower latency, needed for DLSS Frame Generation. Needs a restart.",
            category: Category::Gaming,
            impact: Impact::Medium,
            restart: true,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", name: "HwSchMode", on: d(2), default_off: d(1), when_missing: d(1) }]),
        },
        Tweak {
            id: "game_dvr_off",
            name: "Game Bar recording off (Game DVR)",
            desc: "Turns off Xbox Game Bar captures, including \"record what happened\" (constant background recording of your last minutes). Saves GPU and disk work if it was on. Your own recorder (OBS, ShadowPlay) is not affected.",
            category: Category::Gaming,
            impact: Impact::High,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKCU, path: r"System\GameConfigStore", name: "GameDVR_Enabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\GameDVR", name: "AppCaptureEnabled", on: d(0), default_off: d(1), when_missing: d(1) },
            ]),
        },
        Tweak {
            id: "game_bar_popups_off",
            name: "Game Bar: no start-up tips, no controller shortcut",
            desc: "Stops the Xbox Game Bar from showing its tip pop-up when a game starts and from opening when the big button on a controller is pressed (Settings > Gaming > Game Bar). An open Game Bar overlay costs FPS and takes the focus away from the game. Win+G still opens it.",
            category: Category::Gaming,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\GameBar", name: "UseNexusForGameBarEnabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\GameBar", name: "ShowStartupPanel", on: d(0), default_off: d(1), when_missing: d(1) },
            ]),
        },
        Tweak {
            id: "background_workers_low",
            name: "Windows' background workers yield to the game",
            desc: "Update installers and Windows Update's scan agents and repair helpers (Windows Update Medic, server-initiated healing), the monthly Malicious Software Removal Tool scan, feature-update setup, Windows' servicing host (DISM, which repairs and cleans the system files), the automatic Disk Cleanup, the system assessment benchmark (WinSAT), the error report sender, the drive optimizer, the .NET optimizer, the compatibility scanner, the search indexer, System Restore and the Edge / Chrome / Brave / OneDrive updaters can start while you play. Windows now starts them with below-normal CPU priority and low disk priority (Image File Execution Options, the same Windows mechanism as the THE FINALS priority boost), so when they run they wait for the game instead of competing with it. They still do their work, and at full speed when the PC is otherwise idle. Nothing touches the game, Windows Defender or Windows Update itself.",
            category: Category::Gaming,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\TiWorker.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\TiWorker.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\MoUsoCoreWorker.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\MoUsoCoreWorker.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\mscorsvw.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\mscorsvw.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\ngen.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\ngen.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\ngentask.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\ngentask.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\CompatTelRunner.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\CompatTelRunner.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\DeviceCensus.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\DeviceCensus.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SearchIndexer.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SearchIndexer.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SearchProtocolHost.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SearchProtocolHost.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SearchFilterHost.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SearchFilterHost.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SrTasks.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SrTasks.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\MicrosoftEdgeUpdate.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\MicrosoftEdgeUpdate.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\GoogleUpdate.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\GoogleUpdate.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\GoogleUpdater.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\GoogleUpdater.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\BraveUpdate.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\BraveUpdate.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\OneDriveStandaloneUpdater.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\OneDriveStandaloneUpdater.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\UsoClient.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\UsoClient.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\WaaSMedicAgent.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\WaaSMedicAgent.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\MRT.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\MRT.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\WaaSMedicAgent.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\WaaSMedicAgent.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SIHClient.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SIHClient.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SetupHost.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SetupHost.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Defrag.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Defrag.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\DismHost.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\DismHost.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\cleanmgr.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\cleanmgr.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\WinSAT.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\WinSAT.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\wermgr.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\wermgr.exe\PerfOptions", name: "IoPriority", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "launcher_helpers_low",
            name: "Game launcher helpers yield to the game",
            desc: "Game launchers keep running while you play: Steam and Epic with their web helpers (store pages, friends list, overlay browser), the EA app, Battle.net, Ubisoft Connect and GOG Galaxy's helper. Windows now starts those with below-normal CPU priority, so they only get CPU time the game doesn't need. The launchers work as before; the overlay browser can open a little slower when the CPU is fully busy. Takes effect the next time the launcher starts. Optional.",
            category: Category::Gaming,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\steamwebhelper.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\EpicWebHelper.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\EADesktop.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Battle.net.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\upc.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\GalaxyClient Helper.exe\PerfOptions", name: "CpuPriorityClass", on: d(5), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "finals_compat_clean",
            name: "Remove old compatibility settings from THE FINALS",
            desc: "Removes \"Disable fullscreen optimizations\", \"Run in compatibility mode for Windows 7/8\", reduced-colour settings and a Fault Tolerant Heap entry (Windows adds that by itself after repeated crashes and it slows the game's memory handling) from the game's exe files. On a DirectX 12 game they block the modern flip-model presentation and can add latency. Other settings like Run as administrator stay. Switching it back restores the old settings.",
            category: Category::Finals,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::CompatClean,
        },
        Tweak {
            id: "keep_gpu_driver",
            name: "Windows doesn't swap your graphics driver",
            desc: "Windows Update sometimes replaces the AMD (or NVIDIA) driver you installed with an older one, which breaks AMD Software and can cost FPS. This sets \"Device installation settings\" to No, as AMD's support article recommends. Windows then stops downloading drivers and device apps automatically for your hardware; you update the graphics driver yourself from AMD/NVIDIA. Windows security updates are not affected. Optional.",
            category: Category::Gaming,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Device Metadata", name: "PreventDeviceMetadataFromNetwork", on: d(1), default_off: d(0), when_missing: d(0) },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows\CurrentVersion\DriverSearching", name: "SearchOrderConfig", on: d(0), default_off: d(1), when_missing: d(1) },
            ]),
        },
        Tweak {
            id: "fth_off",
            name: "Fault Tolerant Heap off",
            desc: "When a program crashes a few times, Windows quietly switches it to the Fault Tolerant Heap, a much slower memory manager meant to hide bugs, and keeps it there. A game that crashed after an update or driver change can stay slowed down this way. This turns the feature off (Microsoft's documented switch); the THE FINALS compatibility cleanup removes an existing entry from the game. Needs a restart.",
            category: Category::Gaming,
            impact: Impact::Medium,
            restart: true,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\FTH", name: "Enabled", on: d(0), default_off: d(1), when_missing: d(1) }]),
        },
        Tweak {
            id: "finals_gpu",
            name: "THE FINALS on the high-performance GPU",
            desc: "Tells Windows to always run THE FINALS on your strongest graphics card. Matters most on laptops with two GPUs. Harmless on desktops.",
            category: Category::Finals,
            impact: Impact::High,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::GpuPrefFinals,
        },
        Tweak {
            id: "defender_exclusion",
            name: "THE FINALS + anti-cheat excluded from Defender scans",
            desc: "Embark's own help page tells players to add THE FINALS and Easy Anti-Cheat to the antivirus exceptions. Windows Defender then stops scanning the game files while the game streams the map, which avoids stutter. Only these game folders; the rest of the PC stays protected. (Only works if Windows Defender is your antivirus.)",
            category: Category::Finals,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::DefenderExclusion,
        },
        Tweak {
            id: "defender_process",
            name: "Files THE FINALS opens skipped by Defender's live scan",
            desc: "Adds THE FINALS' exe files (full paths) as Defender process exclusions: files the game opens anywhere, such as its shader cache in AppData, configs and logs, are no longer scanned in real time while you play. The game files themselves stay covered by the folder exclusion above. Trade-off: Defender's network protection and attack surface reduction rules also skip these processes. Optional. Skipped when you choose to leave Defender untouched.",
            category: Category::Finals,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::DefenderProcess,
        },
        Tweak {
            id: "defender_light",
            name: "Defender scans use less CPU",
            desc: "Microsoft Defender's scheduled scans run at low CPU priority and aim for 30 % CPU instead of the default 50 % (Microsoft's documented settings). If a scan starts while you play, it takes much less from the game. Real-time protection is unchanged. Only works if Windows Defender is your antivirus.",
            category: Category::Gaming,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::DefenderLight,
        },
        Tweak {
            id: "cpu_scheduling_programs",
            name: "Processor scheduling: Programs",
            desc: "Windows gives the app in the foreground (your game) longer and boosted CPU time slices. This is the Windows default for desktop PCs; some tools switch it to \"Background services\", which is meant for servers. Fixes it only if it was changed.",
            category: Category::Power,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: Some(scheduling_programs),
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\PriorityControl", name: "Win32PrioritySeparation", on: d(0x26), default_off: d(2), when_missing: d(2) }]),
        },
        Tweak {
            id: "vrr_windows",
            name: "Variable refresh rate (Windows) on",
            desc: "Windows' own variable refresh rate switch only affects games that do NOT support VRR themselves (mostly older DirectX 11 games), and only with a FreeSync / G-Sync monitor. THE FINALS handles VRR itself, so this changes nothing for it. Above your monitor's refresh rate with V-Sync off, VRR switches itself off and adds no delay either way. Optional, for other games.",
            category: Category::Gaming,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::DxGlobal { key: "VRROptimizeEnable", on: "1", off: "0" },
        },
        Tweak {
            id: "auto_hdr_off",
            name: "Auto HDR off",
            desc: "Auto HDR converts SDR games to HDR with an extra processing pass on every frame. THE FINALS has no HDR of its own, so on an HDR monitor Auto HDR is what gives it HDR: turning it off saves that pass but shows the game in SDR. Only matters if Windows HDR is on. Optional, your choice of looks vs. a little GPU time.",
            category: Category::Gaming,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: Some(auto_hdr_off),
            kind: Kind::DxGlobal { key: "AutoHDREnable", on: "0", off: "1" },
        },
        Tweak {
            id: "windowed_opt",
            name: "Optimizations for windowed games",
            desc: "Faster, lower-latency presentation for DirectX 11 games in borderless or windowed mode. THE FINALS runs on DirectX 12 by default, so this only matters if you launch it with -dx11, and for other games.",
            category: Category::Gaming,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::DxGlobal { key: "SwapEffectUpgradeEnable", on: "1", off: "0" },
        },
        Tweak {
            id: "energy_saver_off",
            name: "Energy saver off (also the \"always on\" and adaptive modes)",
            desc: "Since Windows 11 24H2, Energy saver also exists on desktop PCs and can be set to always on or, in newer builds, to adaptive (Windows switches it on by itself). While it is on, Windows trades performance for lower power use, limits background work and locks the power mode setting. This switches Energy saver off, turns the adaptive mode off and removes the \"always on\" policy if one is set. Does nothing if it was never on. Restart recommended.",
            category: Category::Power,
            impact: Impact::High,
            restart: true,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\Power", name: "EnergySaverState", on: d(2), default_off: d(2), when_missing: d(2) },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows\CurrentVersion\whesvc", name: "ECP_WhatIf", on: d(1), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Power\EnergySaver", name: "EnableEnergySaver", on: Val::Missing, default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "power_plan",
            name: "Ultimate Performance power plan",
            desc: "CPU always ready at full speed, no power-saving delays. Uses more power: on a laptop, only use it while plugged in. Turning it off switches back to your previous plan.",
            category: Category::Power,
            impact: Impact::High,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerPlan,
        },
        Tweak {
            id: "power_mode_best",
            name: "Windows power mode: Best performance",
            desc: "The power mode slider in Settings > System > Power. On the Balanced plan it makes the CPU boost faster and stay boosted. Counts as done if your power plan already runs the CPU at full speed. This is the recommended way for AMD X3D CPUs with two chiplets.",
            category: Category::Power,
            impact: Impact::High,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerModeBest,
        },
        Tweak {
            id: "cpu_boost_aggressive",
            name: "CPU boost mode: Aggressive",
            desc: "Hidden Windows setting (Processor performance boost mode). Windows asks the CPU for its maximum boost clock instead of a moderate one, as soon as the game needs it. Doesn't overclock anything: the CPU stays inside its own limits. Plugged-in setting of your active plan only.",
            category: Category::Power,
            impact: Impact::High,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "54533251-82be-4824-96c1-47b60b740d00", settings: &["be337238-0d82-4146-a960-4f3749d470c7"], on: 2, default_off: 1 },
        },
        Tweak {
            id: "cpu_epp_performance",
            name: "CPU energy preference: Performance",
            desc: "Hidden Windows setting (energy performance preference, used by Intel Speed Shift and AMD CPPC). 0 tells the CPU to favor speed over saving energy, so it raises its clock faster when a fight starts. Set for both core types on Intel CPUs with P- and E-cores. Plugged-in setting only.",
            category: Category::Power,
            impact: Impact::High,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "54533251-82be-4824-96c1-47b60b740d00", settings: &["36687f9e-e3a5-4dbf-b1dc-15eb381c6863", "36687f9e-e3a5-4dbf-b1dc-15eb381c6864"], on: 0, default_off: 50 },
        },
        Tweak {
            id: "core_parking_off",
            name: "CPU core parking off",
            desc: "Windows keeps all CPU cores awake instead of parking idle ones, so a sudden load (explosions, building collapses) never waits for a core to wake up. Plugged-in setting only. Skipped automatically on AMD X3D CPUs with two chiplets, which need core parking to keep games on the cache cores.",
            category: Category::Power,
            impact: Impact::High,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "54533251-82be-4824-96c1-47b60b740d00", settings: &["0cc5b647-c1df-4637-891a-dec35c318583"], on: 100, default_off: 10 },
        },
        Tweak {
            id: "system_responsiveness",
            name: "Less CPU reserved for background tasks (MMCSS)",
            desc: "Windows' multimedia scheduler keeps 20 % of CPU time free for low-priority tasks whenever a multimedia or game thread asks for priority. This lowers it to 10 %, the lowest value Windows accepts (0 is treated as 10 anyway). Only the system-wide value is changed; the per-task audio settings stay at their defaults so music and MIDI apps keep working. Restart recommended.",
            category: Category::Gaming,
            impact: Impact::Low,
            restart: true,
            recommended: true,
            detect: Some(responsiveness_ok),
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile", name: "SystemResponsiveness", on: d(10), default_off: d(20), when_missing: d(20) }]),
        },
        Tweak {
            id: "mmcss_games",
            name: "Game threads get higher priority (MMCSS)",
            desc: "Windows' multimedia scheduler has a Games profile for threads of the game in front. This raises its priority from 2 to 6 inside that foreground band, so game threads that register with the scheduler are served before other multimedia work. The scheduling category stays Medium on purpose: the High category is meant for pro audio, ignores this priority and can push game threads above sound and system work. It only affects games that use this scheduler; nothing changes for others. Restart recommended.",
            category: Category::Gaming,
            impact: Impact::Low,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games", name: "Priority", on: d(6), default_off: d(2), when_missing: d(2) },
            ]),
        },
        Tweak {
            id: "memory_compression_off",
            name: "Memory compression off",
            desc: "Windows compresses rarely used memory to fit more into RAM, which costs CPU time whenever it compresses or unpacks. With 16 GB of RAM or more that's rarely needed. Turn it back on if you often run out of RAM. Needs a restart.",
            category: Category::Gaming,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::MmAgentOff("MemoryCompression"),
        },
        Tweak {
            id: "page_combining_off",
            name: "Page combining off",
            desc: "Windows scans RAM in the background for identical memory pages and merges them to save memory. Switching it off saves that background work; with plenty of RAM the saved memory doesn't matter. Needs a restart.",
            category: Category::Gaming,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::MmAgentOff("PageCombining"),
        },
        Tweak {
            id: "kernel_in_ram",
            name: "Windows kernel and drivers stay in RAM",
            desc: "Windows may move parts of its own kernel and drivers out of RAM to the page file when they haven't been used for a while; using them again then has to read them back from the SSD, which can show up as a short hitch, for example the first moments after the PC was idle. This keeps them in RAM. Microsoft notes it helps on PCs with a lot of memory; with 16 GB or more the few hundred MB it keeps reserved don't matter. Needs a restart. Optional.",
            category: Category::Gaming,
            impact: Impact::Low,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management", name: "DisablePagingExecutive", on: d(1), default_off: d(0), when_missing: d(0) },
            ]),
        },
        Tweak {
            id: "power_throttling_off",
            name: "Power throttling off",
            desc: "Stops Windows from running background apps in its power-saving mode (EcoQoS). Only worth it if a background app you rely on gets slowed down, for example OBS recording while minimized, or Discord on an Intel 12th gen or newer CPU with efficiency cores. Otherwise leave it: Microsoft explains that throttled background work leaves more thermal headroom for the game in the foreground, which also fits the \"background workers yield to the game\" boost. Optional; restart recommended.",
            category: Category::Power,
            impact: Impact::Low,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling", name: "PowerThrottlingOff", on: d(1), default_off: Val::Missing, when_missing: d(0) }]),
        },
        Tweak {
            id: "cpu_max_state_full",
            name: "Maximum processor state 100 % (plugged in)",
            desc: "Many \"cooler CPU\" guides set the maximum processor state to 99 %, which quietly switches off boost clocks and costs a lot of FPS. This makes sure your active power plan lets the CPU reach 100 % while plugged in. Does nothing if it already does.",
            category: Category::Power,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "54533251-82be-4824-96c1-47b60b740d00", settings: &["bc5038f7-23e0-4960-96da-33abaf5935ec", "bc5038f7-23e0-4960-96da-33abaf5935ed"], on: 100, default_off: 100 },
        },
        Tweak {
            id: "cpu_freq_uncapped",
            name: "No CPU frequency cap (plugged in)",
            desc: "Windows can cap the CPU at a fixed MHz value (Maximum processor frequency), which some tools and guides set to keep temperatures down. This sets it back to 0 = unlimited while plugged in, so the CPU can use its full boost clock. Does nothing if there is no cap.",
            category: Category::Power,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "54533251-82be-4824-96c1-47b60b740d00", settings: &["75b0ae3f-bce0-45a7-8c89-c9611c25e100", "75b0ae3f-bce0-45a7-8c89-c9611c25e101"], on: 0, default_off: 0 },
        },
        Tweak {
            id: "cooling_active",
            name: "System cooling policy: Active (plugged in)",
            desc: "With the Passive policy Windows slows the CPU down first when it gets warm and only then speeds up the fans. Active speeds up the fans first and keeps the CPU at full speed. This sets Active while plugged in. Does nothing if it is already Active.",
            category: Category::Power,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "54533251-82be-4824-96c1-47b60b740d00", settings: &["94d3a615-a899-4ac5-ae2b-e4d8f634367f"], on: 1, default_off: 1 },
        },
        Tweak {
            id: "latency_hint_full",
            name: "Full CPU speed on latency hints (plugged in)",
            desc: "When Windows detects input or another time-critical event coming up, it raises CPU performance to a set level for a moment (latency sensitivity hint). This sets that level to 100 % while plugged in, so mouse and keyboard input always meet a CPU at full speed. Only changes the plugged-in setting of your active power plan.",
            category: Category::Power,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "54533251-82be-4824-96c1-47b60b740d00", settings: &["619b7505-003b-4e82-b7a6-4dd29c300971", "619b7505-003b-4e82-b7a6-4dd29c300972"], on: 100, default_off: 99 },
        },
        Tweak {
            id: "cpu_ramp_fast",
            name: "CPU clocks up fast, down slow (plugged in)",
            desc: "Power plan: the CPU reacts to load spikes faster. Newer CPUs (current Ryzen and Intel) manage their own clocks in autonomous mode; for them this sets the autonomous activity window to 1 ms, the time over which the CPU judges how busy it is, so a short spike in a fight gets full clocks right away instead of being averaged out. Older CPUs where Windows picks the clock instead get its settings: straight to top speed when load rises (Rocket), down one step at a time, lower thresholds for both. Windows ignores whichever half doesn't apply to your CPU. Slightly more power use at idle.",
            category: Category::Power,
            impact: Impact::Medium,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::PowerMulti(&[
                ("54533251-82be-4824-96c1-47b60b740d00", "465e1f50-b610-473a-ab58-00d1077dc418", 2),
                ("54533251-82be-4824-96c1-47b60b740d00", "40fbefc7-2e9d-4d25-a185-0cfd8574bac6", 1),
                ("54533251-82be-4824-96c1-47b60b740d00", "06cadf0e-64ed-448a-8927-ce7bf90eb35d", 10),
                ("54533251-82be-4824-96c1-47b60b740d00", "12a0ab44-fe28-4fa9-b3bd-4b64f44960a6", 8),
                // autonomous activity window (PERFAUTONOMOUSWINDOW, microseconds): the only one of these that CPPC v2 autonomous CPUs use
                ("54533251-82be-4824-96c1-47b60b740d00", "cfeda3d0-7697-4566-a922-a9086cd49dfa", 1000),
            ]),
        },
        Tweak {
            id: "gpu_power_max",
            name: "Graphics power settings: maximum performance (plugged in)",
            desc: "Graphics drivers can add their own power-saving settings to your power plan: \"ATI PowerPlay\" (AMD), \"Intel Graphics Power Plan\", the switchable-graphics GPU preference and the AMD power slider on Ryzen laptops. This sets every one your PC has to maximum performance while plugged in. Only the ones that exist on your PC are changed.",
            category: Category::Power,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerMulti(&[
                // ATI PowerPlay, Intel graphics plan, AMD power slider: the highest index is maximum performance
                ("f693fb01-e858-4f00-b20f-f30e12ac06d6", "191f65b5-d45c-4a4f-8aae-1ab8bfd980e6", HIGHEST),
                ("44f3beca-a7c0-460e-9df2-bb8b99e0cba6", "3619c3f2-afb2-4afc-b0e9-e7fef372de36", HIGHEST),
                // switchable graphics: 2 = maximize performance (3 would force the power-saving GPU)
                ("e276e160-7cb0-43c6-b20b-73f5dce39954", "a1662ab2-9d34-4e53-ba8b-2639b9e20857", 2),
                ("c763b4ec-0e50-4b6b-9bed-2b92a6ee884e", "7ec1751b-60ed-4588-afb5-9819d3d77d90", HIGHEST),
            ]),
        },
        Tweak {
            id: "throttle_states_off",
            name: "CPU throttle states off (plugged in)",
            desc: "Throttle states (T-states) slow the CPU by skipping clock cycles, an old power-saving method on top of normal clock speeds. This tells Windows not to use them while plugged in, so the CPU only changes speed the normal way. Only changes the plugged-in setting of your active power plan.",
            category: Category::Power,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "54533251-82be-4824-96c1-47b60b740d00", settings: &["3b04d4fd-1cc7-4f23-ab1c-d1337819c4bb"], on: 0, default_off: 1 },
        },
        Tweak {
            id: "device_idle_performance",
            name: "Device idle policy: Performance (plugged in)",
            desc: "Tells drivers to use their performance idle timeouts instead of power-saving ones, so devices wait longer before powering down between uses. Only changes the plugged-in setting of your active power plan.",
            category: Category::Power,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "fea3413e-7e05-4911-9a71-700331f1c294", settings: &["4faab71a-92e5-4726-b531-224559672d19"], on: 0, default_off: 1 },
        },
        Tweak {
            id: "usb3_lpm_off",
            name: "USB 3 link power saving off (plugged in)",
            desc: "USB 3 connections can drop into low-power link states (U1/U2) between data transfers and need a moment to wake up again. This keeps the links of your mouse, keyboard, headset and USB drives fully awake. Only changes the plugged-in setting of your active power plan.",
            category: Category::Power,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "2a737441-1930-4402-8d77-b2bebba308a3", settings: &["d4e98f31-5ffe-4ce1-be31-1b38b384c009"], on: 0, default_off: 1 },
        },
        Tweak {
            id: "nvme_power_off",
            name: "NVMe SSD deep sleep off (plugged in)",
            desc: "M.2 NVMe SSDs drop into non-operational power states after a short idle time and need up to several milliseconds to wake, which can show up as hitches when the game loads map data. This sets the power state transition latency tolerance to 0 ms (the value Windows' own Performance plan uses), so the SSD stays in its working states. Only changes the plugged-in setting of your active power plan.",
            category: Category::Power,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "0012ee47-9041-4b5d-9b77-535fba8b1442", settings: &["fc95af4d-40e7-4b6d-835a-56d131dbc80e", "dbc9e238-6de9-49e3-92cd-8c2b4946b472"], on: 0, default_off: 100 },
        },
        Tweak {
            id: "sata_lpm_off",
            name: "SATA link power saving off (plugged in)",
            desc: "SSDs and hard disks connected by SATA cable can put their link to sleep between reads (HIPM/DIPM) and need a moment to wake it, which can show up as small hitches while a game streams the map from that drive. This keeps the link active. No effect on NVMe (M.2 PCIe) drives. Only changes the plugged-in setting of your active power plan.",
            category: Category::Power,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "0012ee47-9041-4b5d-9b77-535fba8b1442", settings: &["0b2d69d7-a2a1-449c-9680-f91c70521c60"], on: 0, default_off: 1 },
        },
        Tweak {
            id: "device_powersave_off",
            name: "Device power saving off (USB hubs, mouse, keyboard, controllers)",
            desc: "Switches off \"Allow the computer to turn off this device to save power\" for every device that has it: USB hubs and controllers, mouse, keyboard, gamepads, Bluetooth, audio. A device that was put to sleep needs a moment to wake, which shows up as a missed first input or a short hitch. Network adapters are handled by their own boost. Devices you plug in later are not covered until you switch this on again.",
            category: Category::Power,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::DevicePowerOff,
        },
        Tweak {
            id: "fast_startup_off",
            name: "Fast Startup off (every start is a clean start)",
            desc: "With Fast Startup, \"Shut down\" only hibernates Windows' core and drivers and wakes them again at the next start, so driver problems and leftovers can pile up for weeks until you pick Restart. With it off, every start loads Windows and all drivers fresh. Starting the PC takes a few seconds longer. (Already included if you use \"Hibernation off\".)",
            category: Category::Power,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\Session Manager\Power", name: "HiberbootEnabled", on: d(0), default_off: d(1), when_missing: d(1) }]),
        },
        Tweak {
            id: "usb_suspend_off",
            name: "USB selective suspend off (plugged in)",
            desc: "Windows stops putting idle USB devices to sleep, so your mouse, keyboard and headset never need a wake-up moment. Only changes the plugged-in setting of your active power plan; battery stays as it is.",
            category: Category::Power,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "2a737441-1930-4402-8d77-b2bebba308a3", settings: &["48e6b7a6-50f5-4782-a5d4-53bb8f07e226"], on: 0, default_off: 1 },
        },
        Tweak {
            id: "pcie_aspm_off",
            name: "PCI Express power saving off (plugged in)",
            desc: "Keeps the link to your graphics card and NVMe SSD at full power instead of dropping into power-saving states between frames. Avoids small latency spikes. Only the plugged-in setting of your active power plan.",
            category: Category::Power,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "501a4d13-42af-4429-9fd1-a8218c268e20", settings: &["ee12f906-d277-404b-b6da-e5fa1a576df5"], on: 0, default_off: 1 },
        },
        Tweak {
            id: "mouse_accel_off",
            name: "Mouse acceleration off (Enhance pointer precision)",
            desc: "Same distance on your desk = same distance on screen, in menus and on the desktop. THE FINALS aims with raw input, so in-game aim was never affected.",
            category: Category::Input,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKCU, path: MOUSE, name: "MouseSpeed", on: s("0"), default_off: s("1"), when_missing: s("1") },
                RegSet { root: Root::HKCU, path: MOUSE, name: "MouseThreshold1", on: s("0"), default_off: s("6"), when_missing: s("6") },
                RegSet { root: Root::HKCU, path: MOUSE, name: "MouseThreshold2", on: s("0"), default_off: s("10"), when_missing: s("10") },
            ]),
        },
        Tweak {
            id: "finals_priority",
            name: "THE FINALS: above-normal CPU priority",
            desc: "Windows starts THE FINALS (Discovery.exe, Discovery-d.exe, Discovery-e.exe) with \"above normal\" priority, so background apps can't steal CPU time from it. Windows sets this itself when the game starts (Image File Execution Options), no tool touches the running game. Optional: the gain is small on a PC without heavy background apps. Deliberately not \"High\" or \"Realtime\", which can starve audio, voice chat and mouse drivers and cause stutter.",
            category: Category::Finals,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: Some(priority_set),
            kind: Kind::Reg(
                [IFEO_D, IFEO_DD, IFEO_DE]
                    .into_iter()
                    .map(|path| RegSet { root: Root::HKLM, path, name: "CpuPriorityClass", on: d(6), default_off: Val::Missing, when_missing: Val::Missing })
                    .collect(),
            ),
        },
        Tweak {
            id: "access_shortcuts_off",
            name: "Sticky Keys / Filter Keys pop-up off",
            desc: "Pressing Shift 5 times (or holding right Shift / Num Lock) in a game no longer opens the Sticky Keys or Filter Keys window that throws you out of the game. The features themselves stay available in Settings > Accessibility.",
            category: Category::Input,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::AccessKeys,
        },
        Tweak {
            id: "net_powersave_off",
            name: "Network adapter never switched off to save power",
            desc: "Turns off \"Allow the computer to turn off this device to save power\" on your Ethernet and Wi-Fi adapters, so Windows never puts them to sleep (a sleeping adapter can cause short disconnects or lag spikes). Your connection may drop for a second while it is applied.",
            category: Category::Network,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::NetPowerSaveOff,
        },
        Tweak {
            id: "eee_off",
            name: "Energy-Efficient Ethernet off",
            desc: "Wired network only. EEE lets the network chip nap between packets; Intel's own guide says waking up can add a little latency. Also covers the driver's other link power savers: Realtek \"Green Ethernet\", \"Power Saving Mode\" and \"Gigabit Lite\", Intel \"System Idle Power Saver\". Your connection drops for a second while it is applied.",
            category: Category::Network,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::EeeOff,
        },
        Tweak {
            id: "rss_on",
            name: "Receive Side Scaling (RSS) on",
            desc: "Network traffic is processed on several CPU cores instead of one (system-wide switch and each adapter), so a busy match never piles all network work onto the core the game needs. Windows default; some tweak tools turn it off. Only adapters that support it (most Ethernet, few Wi-Fi). Your connection may drop for a second while it is applied.",
            category: Category::Network,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::RssOn,
        },
        Tweak {
            id: "rss_base_cpu",
            name: "Network interrupts off CPU core 0",
            desc: "Windows and many drivers pile their background work onto CPU core 0, so game network packets can queue behind it. This tells your network card to hand its traffic to core 2 instead (Receive Side Scaling base processor). Safe and reversible; the effect is usually small. Only changes adapters that have RSS on. Your connection drops for a second while it is applied.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::RssBaseCpu(2),
        },
        Tweak {
            id: "rss_queues_max",
            name: "More network receive queues",
            desc: "With Receive Side Scaling on, the network card can split incoming traffic into several queues handled by different CPU cores. This sets the number of queues to the most your driver allows, so a download or voice chat lands on other cores than the game's connection. The game's own traffic is one connection and stays on one core either way. Your connection drops for a second while it is applied. Optional.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::RssQueuesMax,
        },
        Tweak {
            id: "rsc_off",
            name: "TCP packet bundling (RSC) off",
            desc: "The network card can bundle incoming TCP packets into bigger chunks before Windows sees them (Receive Segment Coalescing), which saves CPU but adds a little delay. This hands them over one at a time instead. It's the TCP twin of the UDP setting above; THE FINALS uses UDP, so this mainly helps other traffic (downloads, web) feel snappier while you play. Works on any network card that supports it. Your connection drops for a second while it is applied. Optional.",
            category: Category::Network,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::RscOff,
        },
        Tweak {
            id: "lso_off",
            name: "Large send offload off",
            desc: "The network card can take big chunks of outgoing TCP data (uploads, a stream, a download's replies) and cut them into packets itself. Some network drivers send those as bursts that briefly crowd the line and add small ping spikes to the game's own packets. This switches it off, so Windows sends evenly. Costs a little CPU for big uploads, which a modern CPU doesn't notice. Your connection drops for a second while it is applied. Optional.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::LsoOff,
        },
        Tweak {
            id: "packet_coalescing_off",
            name: "Packet coalescing off",
            desc: "Some network cards (many Wi-Fi and newer Ethernet cards) hold incoming packets back for a moment and hand them over in groups, to save power. That waiting adds delay when there is little traffic, which is exactly what a game's small, steady packets are. This switches it off with the driver's own setting (Microsoft's standard *PacketCoalescing keyword); only adapters that have it are changed. Costs a little power. Your connection drops for a second while it is applied. Optional.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::PacketCoalescingOff,
        },
        Tweak {
            id: "nic_buffers_max",
            name: "Network receive / transmit buffers at maximum",
            desc: "Network drivers often ship with small packet buffers to save memory. Microsoft's network tuning guide: a low receive buffer value results in dropped packets and decreased performance, increase it to the maximum; Intel says the same for its adapters. This sets both buffers to the largest value your driver allows, so a burst of packets (a download next to the game, a moment where the PC is busy) isn't dropped. Costs a few MB of RAM. Your connection drops for a second while it is applied. Optional.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::NicBuffersMax,
        },
        Tweak {
            id: "intmod_off",
            name: "Network interrupt moderation off (lowest network latency)",
            desc: "Interrupt moderation makes the network chip collect several packets before telling the CPU, which saves CPU time on busy servers but adds a small delay to every packet. A gaming PC receives only a few hundred game packets per second, so turning it off costs almost no CPU and delivers each packet to the game right away. Microsoft describes it as a trade-off between CPU savings and latency. Optional. Your connection drops for a second while it is applied.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::IntModOff,
        },
        Tweak {
            id: "network_throttling_off",
            name: "Network throttling off",
            desc: "While a game or media app uses Windows' multimedia scheduler, Windows limits how many network packets per millisecond it processes for everything else (NetworkThrottlingIndex, default 10). This removes the limit, so packets aren't held back during play. Restart recommended. Optional.",
            category: Category::Network,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile", name: "NetworkThrottlingIndex", on: d(0xFFFF_FFFF), default_off: d(10), when_missing: d(10) },
            ]),
        },
        Tweak {
            id: "flow_control_off",
            name: "Flow control off",
            desc: "Wired network adapters can pause sending when the router asks for it (flow control). Many routers send these pause requests under load, which shows up as small lag spikes. This switches flow control off on your wired adapters. Your connection drops for a second while it is applied. Optional.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::FlowControlOff,
        },
        Tweak {
            id: "uro_off",
            name: "UDP packet bundling (URO) off",
            desc: "Since Windows 11 24H2 the network card may bundle incoming UDP packets before Windows sees them (UDP Receive Segment Coalescing). Games send their traffic as UDP, so this makes sure each packet is handed on at once. The effect is usually small. Only offered on Windows versions that have it. Optional.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::UroOff,
        },
        Tweak {
            id: "checksum_on",
            name: "Network checksum offloads on",
            desc: "Lets the network chip check and build packet checksums instead of the CPU (IP, TCP and UDP, sending and receiving). This is Windows' and the driver's default (\"Rx & Tx Enabled\"), but old internet tweak tools often switch it off, which moves that work onto the CPU. Does nothing if it was never changed. Your connection may drop for a second while it is applied.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::ChecksumOn,
        },
        Tweak {
            id: "steam_overlay_finals",
            name: "THE FINALS: Steam overlay off (not recommended)",
            desc: "Can raise FPS a little, but not recommended, because you lose functionality: Steam's overlay is switched off for THE FINALS only (the same as unticking \"Enable the Steam Overlay while in-game\" in the game's Steam properties). The overlay hooks into the game's picture to draw on top of it; without it there is one less thing working inside the game every frame. What you lose in THE FINALS while it is on: Shift+Tab (friends, chat, browser), Steam's payment window, so Multibucks can't be bought, Steam screenshots (F12) and Steam game recording. Your other Steam games keep their overlay. Steam must be closed while you switch it (Steam saves this setting when it exits and would undo it); only THE FINALS' entry in Steam's settings file is changed, and a copy of the file is kept first.",
            category: Category::Finals,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::SteamOverlayFinals,
        },
        Tweak {
            id: "qos_finals",
            name: "THE FINALS network traffic marked high priority (DSCP 46)",
            desc: "Marks the game's packets with DSCP 46 (Expedited Forwarding, the mark used for voice calls) through Windows' own Policy-based QoS. Routers that prioritise by this mark, such as Wi-Fi with WMM or routers with gaming QoS, then send your game packets before downloads and streams on the same network. If your router ignores the mark, nothing changes. Nothing touches the game itself. Needs a restart.",
            category: Category::Finals,
            impact: Impact::Low,
            restart: true,
            recommended: true,
            detect: None,
            kind: Kind::QosFinals,
        },
        Tweak {
            id: "tcp_autotune",
            name: "TCP auto-tuning back to normal",
            desc: "Many old \"internet speed\" tweaks turn TCP receive window auto-tuning off or restrict it, which slows downloads and game patches. This puts it back to Windows' default (normal). Does nothing if it was never changed. Switching it back restores your old level.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::TcpAutotune,
        },
        Tweak {
            id: "swift_pair_off",
            name: "Bluetooth Swift Pair listening off",
            desc: "With Swift Pair on, Windows keeps listening for Bluetooth devices nearby that are in pairing mode, to pop up a \"Connect\" notification. Microsoft's own hardware guide notes that this listening shares air time with Wi-Fi when both run on the same radio, which most Wi-Fi cards with Bluetooth do. This switches the pop-up off; devices you already paired keep working, and new ones pair in Settings > Bluetooth & devices as usual. Does nothing on PCs without Bluetooth.",
            category: Category::Network,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\Bluetooth", name: "QuickPair", on: d(0), default_off: d(1), when_missing: d(1) }]),
        },
        Tweak {
            id: "wifi_roam_low",
            name: "Wi-Fi roaming aggressiveness lowest",
            desc: "Wi-Fi only. Your Wi-Fi card regularly scans for a stronger access point to switch to, and every scan briefly takes it off your network, which shows up as ping spikes. A desktop PC doesn't move, so this sets roaming to the lowest level the driver offers. Your connection drops for a second while it is applied.",
            category: Category::Network,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::WifiRoamLow,
        },
        Tweak {
            id: "wifi_mimo_no_smps",
            name: "Wi-Fi: all antennas stay awake (MIMO power save off)",
            desc: "Wi-Fi only, for cards whose driver has the \"MIMO power save mode\" setting (Intel and others). On the default (Auto SMPS) the card may switch antennas off to save power and tell the router to send with fewer streams; on \"No SMPS\" all antennas always stay on (Intel's description), so incoming game traffic never waits for the card to wake its antennas up. MSI recommends this for Wi-Fi 6E. Costs a little battery on a laptop. Your connection drops for a second while it is applied. Optional.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::WifiMimoNoSmps,
        },
        Tweak {
            id: "wifi_fast_band",
            name: "Wi-Fi prefers the fastest band (6 or 5 GHz)",
            desc: "Wi-Fi only, for cards whose driver has the \"Preferred band\" setting. When your router sends the same network on several bands, the card picks 6 GHz (or 5 GHz if it has no 6 GHz) instead of deciding itself, and it can otherwise land on crowded 2.4 GHz, where microwaves, Bluetooth and the neighbours' networks cause ping spikes. MSI recommends \"Prefer 6GHz band\" for Wi-Fi 6E. Trade-off: 5 and 6 GHz reach less far through walls, so leave this off if your PC is far from the router. Your connection drops for a second while it is applied. Optional.",
            category: Category::Network,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::WifiFastBand,
        },
        Tweak {
            id: "wifi_max_perf",
            name: "Wi-Fi power saving off (plugged in)",
            desc: "Wi-Fi adapter power saving mode set to Maximum Performance in your active power plan, so the Wi-Fi chip doesn't doze between packets. Only matters if you play over Wi-Fi.",
            category: Category::Network,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::PowerSetting { sub: "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1", settings: &["12bbebe6-58d6-4636-95bb-3217ef867c1a"], on: 0, default_off: 0 },
        },
        Tweak {
            id: "update_bandwidth_limit",
            name: "Limit background update downloads to 25 % of your internet",
            desc: "Windows Update and Store app updates downloading in the background can fill your connection and cause ping spikes and lag mid-match. This caps automatic background downloads at 25 % of your available download speed (Microsoft's Delivery Optimization policy). Updates still install, just a bit slower. Downloads you start yourself are not limited. Windows Settings may show \"some settings are managed by your organization\" for this; that's normal for this policy.",
            category: Category::Network,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: Some(update_bw_ok),
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", name: "DOPercentageMaxBackgroundBandwidth", on: d(25), default_off: Val::Missing, when_missing: d(0) }]),
        },
        Tweak {
            id: "delivery_opt_off",
            name: "No Windows Update uploads to other PCs",
            desc: "If set to \"devices on the internet\", Windows uploads updates to other people's PCs, which uses your upload bandwidth and can raise your ping. The Windows default (local network only) is already fine. This turns peer uploads off completely. Updates still download normally.",
            category: Category::Network,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: Some(delivery_ok),
            kind: Kind::Reg(vec![RegSet {
                root: Root::HKU,
                path: r"S-1-5-20\Software\Microsoft\Windows\CurrentVersion\DeliveryOptimization\Settings",
                name: "DownloadMode",
                on: d(0),
                default_off: Val::Missing,
                when_missing: d(1),
            }]),
        },
        Tweak {
            id: "smart_dns_off",
            name: "DNS asks one network at a time",
            desc: "With several network connections (Wi-Fi and cable, VPN, virtual adapters), Windows sends every name lookup to all of them at once and takes the fastest answer. This makes it use the preferred connection first, like Microsoft's security baselines do. Fewer duplicate lookups, and they don't leak past a VPN. Normal internet keeps working. Optional.",
            category: Category::Network,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows NT\DNSClient", name: "DisableSmartNameResolution", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "llmnr_off",
            name: "LLMNR name lookups off",
            desc: "Turns off LLMNR, an old way for Windows to find other PCs by name by asking everyone on the network. Microsoft's own security baselines switch it off, because other devices can answer with fake replies. Normal internet, DNS and finding devices on your network keep working. Optional.",
            category: Category::Network,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows NT\DNSClient", name: "EnableMulticast", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "prefer_ipv4",
            name: "Prefer IPv4 over IPv6",
            desc: "Windows normally prefers IPv6 when a server has both. Some internet providers route IPv6 worse than IPv4, which can mean a higher ping to game and chat servers. This sets the value Microsoft recommends instead of switching IPv6 off: IPv6 stays fully working, Windows just tries IPv4 first. If your IPv6 settings were already changed by something else, they are left alone. Needs a restart. Optional.",
            category: Category::Network,
            impact: Impact::Low,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters", name: "DisabledComponents", on: d(0x20), default_off: d(0), when_missing: d(0) },
            ]),
        },
        Tweak {
            id: "trim_on",
            name: "SSD TRIM on",
            desc: "TRIM tells your SSD which blocks are free, so it stays fast when writing (game updates, shader caches). Windows normally has it on; this makes sure it is.",
            category: Category::Storage,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::TrimOn,
        },
        Tweak {
            id: "widgets_off",
            name: "Widgets off",
            desc: "Turns off the Widgets board (news, weather) with Microsoft's official policy. Its WebView2 processes often use a few hundred MB of RAM in the background. The lock screen widgets have their own switch.",
            category: Category::Gaming,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Dsh", name: "AllowNewsAndInterests", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "lockscreen_widgets_off",
            name: "Lock screen widgets off",
            desc: "Removes the widgets on the lock screen (weather, stocks, traffic, news) with Microsoft's official policy, so Windows stops fetching their content in the background. The lock screen keeps the clock and your picture.",
            category: Category::Gaming,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Dsh", name: "DisableWidgetsOnLockScreen", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\Lock Screen", name: "LockScreenWidgetsEnabled", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "edge_background_off",
            name: "Edge doesn't run in the background",
            desc: "Microsoft Edge policies: no Startup boost (Edge pre-loading at sign-in) and no background mode (Edge processes kept running after you close it). Edge opens a little slower, but uses nothing while you play. Edge will say it is \"managed by your organization\" - that is just these policies.",
            category: Category::Gaming,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Edge", name: "StartupBoostEnabled", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Edge", name: "BackgroundModeEnabled", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "background_apps_off",
            name: "Store apps can't run in the background",
            desc: "Windows policy: apps from the Microsoft Store (Phone Link, Mail, News, Xbox app helpers...) only run while open. Saves RAM and CPU. Optional, because those apps then can't show notifications while closed. Steam, Discord and normal desktop programs are not affected.",
            category: Category::Gaming,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", name: "LetAppsRunInBackground", on: d(2), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "sysmain_off",
            name: "SysMain (Superfetch) off",
            desc: "SysMain preloads apps you often use into RAM and reorganises files in the background, which can cause disk and CPU activity at random moments. With an SSD and plenty of RAM (16 GB or more) it brings almost nothing, so turning it off just removes that background work. On an HDD-only PC leave it on. Switching it back restores the original start type. Optional.",
            category: Category::Storage,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::ServiceOff("SysMain"),
        },
        Tweak {
            id: "search_indexing_off",
            name: "Search indexing off (Windows Search service)",
            desc: "Stops the service that keeps reading your files to build the search index, which can cause disk and CPU spikes in the background, for example after a game update. Start menu app search still works; searching inside files and Outlook gets slower. Switching it back on restores the original start type. Optional.",
            category: Category::Storage,
            impact: Impact::Medium,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::ServiceOff("WSearch"),
        },
        Tweak {
            id: "store_autoupdate_off",
            name: "Store apps don't update by themselves",
            desc: "Microsoft Store apps normally download and install their updates in the background whenever they like, which means disk and CPU work at random moments, also mid-match. With this policy they only update when you open the Store and press \"Get updates\". Remember to do that now and then: app updates include security fixes. Windows 11 Home may ignore this policy. Optional.",
            category: Category::Storage,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\WindowsStore", name: "AutoDownload", on: d(2), default_off: Val::Missing, when_missing: d(4) }]),
        },
        Tweak {
            id: "short_names_off",
            name: "No 8.3 short file names for new files",
            desc: "For every new file NTFS also creates an old DOS-style short name (PROGRA~1). Microsoft documents that this slows file creation and folder listings, most in folders with very many files. This stops creating them for new files; existing ones stay. Very old installers from the DOS/Windows 95 era may need short names. Optional.",
            category: Category::Storage,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\FileSystem", name: "NtfsDisable8dot3NameCreation", on: d(1), default_off: d(2), when_missing: d(2) }]),
        },
        Tweak {
            id: "hdd_never_sleep",
            name: "Hard disks never go to sleep (plugged in)",
            desc: "Only matters if you have a hard disk (HDD): it no longer spins down after 20 idle minutes, so a game or Steam library on it never stutters while the disk spins back up. SSDs are not affected. Optional.",
            category: Category::Storage,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::PowerSetting { sub: "0012ee47-9041-4b5d-9b77-535fba8b1442", settings: &["6738e2c4-e8a5-4a42-b16a-e040e769756e"], on: 0, default_off: 1200 },
        },
        Tweak {
            id: "last_access_off",
            name: "NTFS last-access timestamps off",
            desc: "Windows stops writing a \"last opened\" time to a file every time it is read. Windows already skips this on drives over 128 GB, so the gain is small; it mainly helps smaller drives. Needs a restart. Optional.",
            category: Category::Storage,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::LastAccessOff,
        },
        Tweak {
            id: "hibernate_off",
            name: "Hibernation off (frees disk space)",
            desc: "Deletes hiberfil.sys, which takes up to 40 % of your RAM size on the Windows drive (e.g. 6 GB with 16 GB RAM). Also turns off Fast Startup, so every shutdown is a clean one. Only for desktops: on a laptop you lose Hibernate.",
            category: Category::Storage,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::HibernateOff,
        },
        Tweak {
            id: "storage_sense",
            name: "Storage Sense on",
            desc: "Windows cleans temporary files by itself when the drive gets low. Windows' default also empties Recycle Bin items older than 30 days; you can change that in Settings > System > Storage > Storage Sense.",
            category: Category::Storage,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy", name: "01", on: d(1), default_off: d(0), when_missing: d(0) }]),
        },
        Tweak {
            id: "telemetry_level",
            name: "Diagnostic data: lowest level",
            desc: "Policy AllowTelemetry = 0: the lowest diagnostic data level your Windows edition allows (on Home and Pro that is \"Required\" only, no optional data). Also turns off feedback notifications, the Customer Experience Improvement Program and application telemetry. Windows Update keeps working. Settings will say some options are \"managed by your organization\" - that is just this policy.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", name: "AllowTelemetry", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", name: "DoNotShowFeedbackNotifications", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\SQMClient\Windows", name: "CEIPEnable", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\AppCompat", name: "AITEnable", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "diagtrack_off",
            name: "Telemetry service off (DiagTrack)",
            desc: "Stops and disables \"Connected User Experiences and Telemetry\", the service that collects and uploads diagnostic data in the background. Windows Update, the Store and games keep working. Switching it back on restores the original start type.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::ServiceOff("DiagTrack"),
        },
        Tweak {
            id: "telemetry_traces_off",
            name: "Telemetry trace sessions off",
            desc: "Windows starts two background event-trace sessions at every boot that record system activity for telemetry (\"Diagtrack-Listener\" and \"SQMLogger\"). Every recorded event costs a little CPU and memory, all the time. This stops them from starting. The diagnostic sessions Task Manager and troubleshooting rely on are left alone. Needs a restart.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: true,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\WMI\Autologger\Diagtrack-Listener", name: "Start", on: d(0), default_off: d(1), when_missing: d(0) },
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\WMI\Autologger\SQMLogger", name: "Start", on: d(0), default_off: d(1), when_missing: d(0) },
            ]),
        },
        Tweak {
            id: "diag_logs_limited",
            name: "Extra diagnostic logs and memory dumps not collected",
            desc: "When Windows sends optional diagnostic data (Windows Insider PCs always do), Microsoft can also ask your PC to collect extra diagnostic logs and full memory dumps in the background. Windows' own policies \"Limit Diagnostic Log Collection\" and \"Limit Dump Collection\" stop that; crash reports stay small. Insider builds keep arriving, because the diagnostic data level itself is not changed.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", name: "LimitDiagnosticLogCollection", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", name: "LimitDumpCollection", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "telemetry_tasks_off",
            name: "Telemetry scheduled tasks off",
            desc: "Disables the background tasks that scan your PC and send compatibility and usage data: Microsoft Compatibility Appraiser (CompatTelRunner.exe, known for sudden CPU spikes), CEIP Consolidator / USB CEIP, the device census tasks (Device Information, they start DeviceCensus.exe), the network-info collector for CEIP (NetTrace GatherNetworkInfo), feedback (SIUF) and error-report queue tasks. Only tasks that exist on your build are touched. Monthly security updates are not affected.",
            category: Category::Privacy,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::TasksOff(&[
                (r"\Microsoft\Windows\Application Experience\", "Microsoft Compatibility Appraiser"),
                (r"\Microsoft\Windows\Application Experience\", "Microsoft Compatibility Appraiser Exp"),
                (r"\Microsoft\Windows\Application Experience\", "ProgramDataUpdater"),
                (r"\Microsoft\Windows\Customer Experience Improvement Program\", "Consolidator"),
                (r"\Microsoft\Windows\Customer Experience Improvement Program\", "UsbCeip"),
                (r"\Microsoft\Windows\Feedback\Siuf\", "DmClient"),
                (r"\Microsoft\Windows\Feedback\Siuf\", "DmClientOnScenarioDownload"),
                (r"\Microsoft\Windows\Windows Error Reporting\", "QueueReporting"),
                (r"\Microsoft\Windows\Device Information\", "Device"),
                (r"\Microsoft\Windows\Device Information\", "Device User"),
                (r"\Microsoft\Windows\NetTrace\", "GatherNetworkInfo"),
            ]),
        },
        Tweak {
            id: "xbox_save_tasks_off",
            name: "Xbox cloud-save sync tasks off",
            desc: "Two scheduled tasks (XblGameSaveTask, XblGameSaveTaskLogon) sync save files of Xbox / Microsoft Store games in the background, at sign-in and when the PC is idle, even if you only play Steam games. Microsoft's own service guidance lists them as fine to disable together with the Xbox Live services. THE FINALS on Steam doesn't use them. Trade-off: Xbox and Game Pass games then sync their cloud saves only while the game runs. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::TasksOff(&[
                (r"\Microsoft\XblGameSave\", "XblGameSaveTask"),
                (r"\Microsoft\XblGameSave\", "XblGameSaveTaskLogon"),
            ]),
        },
        Tweak {
            id: "family_safety_tasks_off",
            name: "Family Safety background tasks off",
            desc: "Microsoft Family Safety's scheduled tasks (FamilySafetyMonitor, FamilySafetyRefreshTask and the older FamilySafetyRefresh / FamilySafetyUpload) start at sign-in and refresh in the background, also on PCs with no family account. Only tasks that exist on your build are touched. Trade-off: screen-time limits and activity reports from Microsoft Family Safety stop working on this PC, so leave this off if a family account manages this PC. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::TasksOff(&[
                (r"\Microsoft\Windows\Shell\", "FamilySafetyMonitor"),
                (r"\Microsoft\Windows\Shell\", "FamilySafetyRefreshTask"),
                (r"\Microsoft\Windows\Shell\", "FamilySafetyRefresh"),
                (r"\Microsoft\Windows\Shell\", "FamilySafetyUpload"),
            ]),
        },
        Tweak {
            id: "diag_tasks_off",
            name: "Background diagnostic tasks off",
            desc: "Turns off scheduled tasks that wake up in the background to collect diagnostics: Power Efficiency Diagnostics (runs a power trace of the whole PC), the disk diagnostic data collector, the compatibility telemetry backup task and the offline Maps updater. Windows Update, Defender and disk maintenance (TRIM) keep running. Switching it back turns the tasks on again.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::TasksOff(&[
                (r"\Microsoft\Windows\Power Efficiency Diagnostics\", "AnalyzeSystem"),
                (r"\Microsoft\Windows\DiskDiagnostic\", "Microsoft-Windows-DiskDiagnosticDataCollector"),
                (r"\Microsoft\Windows\Application Experience\", "MareBackup"),
                (r"\Microsoft\Windows\Maps\", "MapsUpdateTask"),
                (r"\Microsoft\Windows\Maps\", "MapsToastTask"),
            ]),
        },
        Tweak {
            id: "wpbt_off",
            name: "Mainboard maker software isn't installed by the firmware",
            desc: "Mainboards and prebuilt PCs can carry a program in their firmware that Windows runs at every start (Windows Platform Binary Table). That is how ASUS Armoury Crate, MSI and Gigabyte installers come back after you remove them, and those suites run several background services that cost FPS. This tells Windows not to run it. Nothing in the BIOS is changed, already installed software stays, and you can still install it by hand. Exception: company laptops with firmware anti-theft tracking use the same mechanism. Needs a restart.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: true,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\Session Manager", name: "DisableWpbtExecution", on: d(1), default_off: Val::Missing, when_missing: Val::Missing }]),
        },
        Tweak {
            id: "device_apps_auto_off",
            name: "Plugged-in devices don't auto-install maker apps",
            desc: "When you plug in a mouse, keyboard or headset, Windows can download and start the maker's app on its own (Razer Synapse, SteelSeries GG and similar). Those apps run in the background all the time and cost FPS. This blocks the automatic installers and the device app download; drivers still install normally and you can install any app yourself. Optional, because Windows warns that a few devices may need their installer to work fully.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Device Installer", name: "DisableCoInstallers", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\Device Metadata", name: "PreventDeviceMetadataFromNetwork", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "maintenance_heavy_off",
            name: "Windows' background benchmark and memory test off",
            desc: "Two scheduled tasks put real load on the PC when Windows thinks it is idle: WinSAT (Windows' own benchmark of CPU, graphics card and drive, rerun after hardware or driver changes) and the full memory diagnostic (measured by the GamingPCSetup research project as the longest-running maintenance task, 12 to 14 % CPU). If you come back to the PC while they run, the first minutes stutter. Optional, because the memory test can find failing RAM early.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::TasksOff(&[
                (r"\Microsoft\Windows\Maintenance\", "WinSAT"),
                (r"\Microsoft\Windows\MemoryDiagnostic\", "RunFullMemoryDiagnostic"),
                (r"\Microsoft\Windows\MemoryDiagnostic\", "ProcessMemoryDiagnosticEvents"),
            ]),
        },
        Tweak {
            id: "chrome_background_off",
            name: "Chrome doesn't keep running after you close it",
            desc: "Chrome can stay in the background after its last window is closed (Settings > System > \"Continue running background apps when Google Chrome is closed\"), keeping extensions and processes alive while you play. This switches that off with Chrome's official policy. Side effect: Chrome's menu then shows \"Managed by your organisation\". Optional.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Google\Chrome", name: "BackgroundModeEnabled", on: d(0), default_off: Val::Missing, when_missing: Val::Missing }]),
        },
        Tweak {
            id: "brave_background_off",
            name: "Brave doesn't keep running after you close it",
            desc: "Same as the Chrome boost, for Brave: the browser no longer stays in the background after its last window is closed. Set with Brave's official policy; Brave's menu then shows \"Managed by your organisation\". Optional.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\BraveSoftware\Brave", name: "BackgroundModeEnabled", on: d(0), default_off: Val::Missing, when_missing: Val::Missing }]),
        },
        Tweak {
            id: "browser_ai_model_off",
            name: "Browsers don't download a local AI model",
            desc: "Chrome and Edge can silently download an on-device AI model of about 4 GB for their built-in AI features. This browser policy (GenAILocalFoundationalModelSettings) stops the download, and the browsers delete a model they already downloaded. Normal browsing is not affected. The browser will say it is \"managed by your organization\" - that is just this policy. Optional.",
            category: Category::Gaming,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Google\Chrome", name: "GenAILocalFoundationalModelSettings", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Edge", name: "GenAILocalFoundationalModelSettings", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "wer_off",
            name: "Windows crash reports off",
            desc: "When any program crashes or hangs, Windows Error Reporting writes a memory dump and uploads it. For a big program that is seconds of full disk and CPU load, right when you want the PC back. This switches the reports off. THE FINALS has its own crash reporter and is not affected. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows\Windows Error Reporting", name: "Disabled", on: d(1), default_off: d(0), when_missing: d(0) }]),
        },
        Tweak {
            id: "trace_sessions_extra_off",
            name: "More always-on trace sessions off",
            desc: "Besides the telemetry recorders, Windows starts six more event-trace sessions at every boot that log in the background all the time: network state (LwtNetLog), Wi-Fi, mobile data, app start-up, first-run setup and Store licensing. Each logged event costs a little CPU. This stops them from starting. The sessions Task Manager needs stay on. Optional, because Windows' network troubleshooter and the Wi-Fi report have less history to show afterwards. Needs a restart.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\WMI\Autologger\LwtNetLog", name: "Start", on: d(0), default_off: d(1), when_missing: d(0) },
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\WMI\Autologger\WiFiSession", name: "Start", on: d(0), default_off: d(1), when_missing: d(0) },
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\WMI\Autologger\Cellcore", name: "Start", on: d(0), default_off: d(1), when_missing: d(0) },
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\WMI\Autologger\AppModel", name: "Start", on: d(0), default_off: d(1), when_missing: d(0) },
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\WMI\Autologger\CloudExperienceHostOobe", name: "Start", on: d(0), default_off: d(1), when_missing: d(0) },
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control\WMI\Autologger\DataMarket", name: "Start", on: d(0), default_off: d(1), when_missing: d(0) },
            ]),
        },
        Tweak {
            id: "extra_tasks_off",
            name: "Start-up scan, disk-check upload and speech download tasks off",
            desc: "Three more scheduled background tasks: one scans your start-up entries and nags about them, one uploads disk-check statistics to Microsoft, and one downloads speech-recognition models in the background. None is needed for gaming; voice typing keeps the models it already has.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::TasksOff(&[
                (r"\Microsoft\Windows\Application Experience\", "StartupAppTask"),
                (r"\Microsoft\Windows\Autochk\", "Proxy"),
                (r"\Microsoft\Windows\Speech\", "SpeechModelDownloadTask"),
            ]),
        },
        Tweak {
            id: "inventory_off",
            name: "App inventory scanning off",
            desc: "Windows' Inventory Collector scans installed apps, files, devices and drivers in the background and sends the list to Microsoft. This uses Windows' own policy \"Turn off Inventory Collector\". Programs, drivers and updates keep working normally.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\AppCompat", name: "DisableInventory", on: d(1), default_off: Val::Missing, when_missing: Val::Missing }]),
        },
        Tweak {
            id: "pca_off",
            name: "Program Compatibility Assistant off",
            desc: "The Program Compatibility Assistant watches every program you start and checks afterwards whether it had known problems on this Windows version (the \"This program might not have installed correctly\" pop-up). This uses Windows' own policy \"Turn off Program Compatibility Assistant\". Very old programs then don't get its automatic fixes.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\AppCompat", name: "DisablePCA", on: d(1), default_off: Val::Missing, when_missing: Val::Missing }]),
        },
        Tweak {
            id: "office_telemetry_off",
            name: "Microsoft Office telemetry tasks off",
            desc: "If Microsoft Office is installed, its telemetry agent runs at every sign-in and on a timer to collect and upload usage data. This switches those scheduled tasks off. Office itself and its updates keep working. Shows \"not available\" without Office.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::TasksOff(&[
                (r"\Microsoft\Office\", "OfficeTelemetryAgentLogOn2016"),
                (r"\Microsoft\Office\", "OfficeTelemetryAgentFallBack2016"),
                (r"\Microsoft\Office\", "OfficeTelemetryAgentLogOn"),
                (r"\Microsoft\Office\", "OfficeTelemetryAgentFallBack"),
            ]),
        },
        Tweak {
            id: "ai_fabric_off",
            name: "Windows AI Fabric service off",
            desc: "Windows 11's local AI service (WSAIFabricSvc) starts with every boot and can launch WorkloadsSessionHost processes that keep AI models in memory, on some PCs several GB of RAM (MSI support article, Microsoft community reports). It serves AI features such as Recall, Click to Do and AI search in Settings. Switching it off frees that memory; those AI features stop until you switch it back. Only shown on Windows versions that have it.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::ServiceOff("WSAIFabricSvc"),
        },
        Tweak {
            id: "pca_service_off",
            name: "Program Compatibility Assistant service off",
            desc: "The service behind the Program Compatibility Assistant starts with every boot and watches programs you start for known compatibility problems. Microsoft's service guidance marks it OK to disable, and the Program Compatibility Assistant off policy above already switches the assistant itself off, so the service has nothing left to do.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::ServiceOff("PcaSvc"),
        },
        Tweak {
            id: "kiosk_services_off",
            name: "Office and kiosk services off",
            desc: "Services that some Windows versions start with every boot for offices, shops and shared PCs: Distributed Transaction Coordinator, Retail Demo, Work Folders, SIM card profiles, Wi-Fi Protected Setup and the Shared PC account manager. Microsoft's own service guide marks all of them OK to disable. Only the ones your Windows starts automatically are touched.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::ServicesOff { names: &["MSDTC", "RetailDemo", "workfolderssvc", "wlpasvc", "Wcncsvc", "shpamsvc"], only_auto: true },
        },
        Tweak {
            id: "diag_service_off",
            name: "Diagnostic Policy Service off",
            desc: "Starts with every boot and keeps watching for problems, and also records how much CPU, network and battery every app uses (the resource usage history). Microsoft's service guide lists it as one that can be disabled. Windows troubleshooters and the App history page in Task Manager stop working without it; games and the internet are not affected. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::ServiceOff("DPS"),
        },
        Tweak {
            id: "gpu_energy_off",
            name: "GPU energy meter off",
            desc: "A small Windows driver (GpuEnergyDrv) that keeps estimating how much power the graphics card uses, only for the power columns in Task Manager. Switching it off removes that bookkeeping; your graphics driver is not touched. Task Manager then shows no GPU power usage. Fully takes effect after a restart. Optional.",
            category: Category::Gaming,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::ServiceOff("GpuEnergyDrv"),
        },
        Tweak {
            id: "lanman_server_off",
            name: "File and printer sharing server off",
            desc: "The Server service starts with every boot so other PCs can open shared folders and printers on this PC. Microsoft's service guide marks it OK to disable. Opening shares on other PCs keeps working; sharing folders or a printer from this PC stops until you switch it back. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::ServiceOff("LanmanServer"),
        },
        Tweak {
            id: "ip_helper_off",
            name: "IP Helper (IPv6 tunnels) off",
            desc: "Starts with every boot to run IPv6 tunnel technologies such as Teredo for networks without native IPv6. Microsoft's service guide marks it OK to disable. THE FINALS doesn't need it; Xbox party chat and the Xbox networking check in Settings can complain without it. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::ServiceOff("iphlpsvc"),
        },
        Tweak {
            id: "connected_devices_off",
            name: "Connected Devices Platform off",
            desc: "Two services that start with every boot to connect this PC with your phone and other devices. Microsoft's service guide marks both OK to disable. Phone Link, Nearby sharing and clipboard sync between devices stop working. Optional; fully takes effect after a restart.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::ServicesOff { names: &["CDPSvc", "CDPUserSvc"], only_auto: false },
        },
        Tweak {
            id: "maps_service_off",
            name: "Downloaded Maps Manager off",
            desc: "A Windows service that starts with every boot to manage offline maps for the Maps app. Microsoft's own service guidance marks it OK to disable when no app relies on it. Only offline maps in the Maps app stop working.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::ServiceOff("MapsBroker"),
        },
        Tweak {
            id: "autoplay_service_off",
            name: "AutoPlay detection service off",
            desc: "Shell Hardware Detection runs all the time to show the AutoPlay pop-up when you plug in a USB stick, memory card or disc. Microsoft's service guidance marks it OK to disable. USB drives still work and show up in File Explorer, there is just no pop-up. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::ServiceOff("ShellHWDetection"),
        },
        Tweak {
            id: "spooler_off",
            name: "Print Spooler off (no printer)",
            desc: "The Print Spooler starts with every boot and waits for print jobs, even on PCs without a printer. Microsoft's service guidance marks it OK to disable when the PC isn't a print server, and turning it off also closes the door on Print Spooler security holes. Optional: printing, including Microsoft Print to PDF, stops working until you switch it back.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::ServiceOff("Spooler"),
        },
        Tweak {
            id: "mail_sync_off",
            name: "Mail, contacts and calendar sync service off",
            desc: "Sync Host starts with Windows and keeps syncing mail, contacts and calendars for the old Mail and Calendar apps, which Microsoft has replaced with the new Outlook. Microsoft's service guidance marks it OK to disable. Optional; takes effect after a restart.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::ServiceOff("OneSyncSvc"),
        },
        Tweak {
            id: "link_tracking_off",
            name: "Distributed Link Tracking service off",
            desc: "Starts with every boot to keep shortcuts working when linked files move between NTFS drives on a network (an office-network feature). Shortcuts on a home PC keep working without it; Windows finds moved files itself. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::ServiceOff("TrkWks"),
        },
        Tweak {
            id: "ndu_off",
            name: "Network data usage monitor off",
            desc: "The Ndu driver counts how much data every app uses. It's known for memory leaks that slowly grow Windows' kernel memory. With it off, Settings > Network > Data usage stays empty. Needs a restart. Optional.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::ServiceOff("Ndu"),
        },
        Tweak {
            id: "svchost_grouping",
            name: "Fewer service host processes",
            desc: "Windows 11 runs almost every service in its own svchost.exe process once a PC has more than 3.5 GB of RAM. This sets the limit above your RAM size, so Windows groups services into far fewer processes again, as on older Windows. Saves RAM and some background overhead. The trade-off: if one service crashes, the others in its group restart with it. Needs a restart. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SYSTEM\CurrentControlSet\Control", name: "SvcHostSplitThresholdInKB", on: d(0xFFFF_FFFF), default_off: d(0x0038_0000), when_missing: d(0x0038_0000) },
            ]),
        },
        Tweak {
            id: "handwriting_off",
            name: "Pen handwriting recognition removed (no pen)",
            desc: "Windows installs pen handwriting recognition for every language you have. These are the \"Microsoft Ink Handwriting\" entries under Installed apps, which you can't uninstall there and which come back by themselves. This removes the Handwriting language feature that keeps reinstalling them, then the entries. Only matters if you write with a pen or touch screen. Typing, spell check and text recognition in pictures stay. Switching it back reinstalls it through Windows Update. Optional; takes a minute or two, and it isn't an FPS boost.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::HandwritingOff,
        },
        Tweak {
            id: "wmp_legacy_off",
            name: "Legacy Windows Media Player removed",
            desc: "Removes the old Windows Media Player and its network sharing. The new Media Player app stays and plays the same files. Switching it back reinstalls it (may need Windows Update). Optional; takes a minute, finishes after a restart.",
            category: Category::Features,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::WinFeaturesOff { features: &["WindowsMediaPlayer"], caps: &["Media.WindowsMediaPlayer~"] },
        },
        Tweak {
            id: "printing_extras_off",
            name: "Printing extras removed",
            desc: "Removes the XPS Document Writer printer, the Internet Printing Client and the Print Management console. Normal printing and Microsoft Print to PDF stay. Optional; takes a minute, finishes after a restart.",
            category: Category::Features,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::WinFeaturesOff { features: &["Printing-XPSServices-Features", "Printing-Foundation-InternetPrinting-Client"], caps: &["Print.Management.Console~"] },
        },
        Tweak {
            id: "network_extras_off",
            name: "Server network extras removed",
            desc: "Removes SMB Direct (file sharing over server network cards with RDMA, which gaming PCs don't have), Remote Differential Compression and the Work Folders client (office file sync). Normal file sharing and networking stay. Optional; takes a minute, finishes after a restart.",
            category: Category::Features,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::WinFeaturesOff { features: &["SmbDirect", "MSRDC-Infrastructure", "WorkFolders-Client"], caps: &[] },
        },
        Tweak {
            id: "old_tools_off",
            name: "Old Windows tools removed",
            desc: "Removes Internet Explorer mode in Edge, Steps Recorder (deprecated by Microsoft), the PowerShell ISE editor and Windows Hello face recognition. Keep this off if you sign in to Windows with your face through an infrared camera. Optional; takes a minute.",
            category: Category::Features,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::WinFeaturesOff { features: &[], caps: &["Browser.InternetExplorer~", "App.StepsRecorder~", "Microsoft.Windows.PowerShell.ISE~", "Hello.Face."] },
        },
        Tweak {
            id: "vbscript_off",
            name: "VBScript removed",
            desc: "Microsoft has deprecated VBScript and plans to switch it off by default; it's a classic way for malware to run scripts. A very old installer or tool might still need it: then switch this back. Optional; takes a minute.",
            category: Category::Features,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::WinFeaturesOff { features: &[], caps: &["VBSCRIPT~"] },
        },
        Tweak {
            id: "wmic_off",
            name: "WMIC command-line tool removed",
            desc: "Microsoft has deprecated the WMIC tool and new Windows installs no longer include it; PowerShell does everything it did. Removing it also takes away a tool malware likes to use. Optional; takes a minute.",
            category: Category::Features,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::WinFeaturesOff { features: &[], caps: &["WMIC~"] },
        },
        Tweak {
            id: "fax_scan_off",
            name: "Windows Fax and Scan removed",
            desc: "Removes the old Windows Fax and Scan app. Scanning with your scanner's own app or the Windows Scan app keeps working. Optional; takes a minute.",
            category: Category::Features,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::WinFeaturesOff { features: &[], caps: &["Print.Fax.Scan~"] },
        },
        Tweak {
            id: "math_input_off",
            name: "Math Input Panel removed",
            desc: "Removes the Math Input Panel, which turns handwritten math formulas into text and only works with a pen. Optional; takes a minute.",
            category: Category::Features,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::WinFeaturesOff { features: &[], caps: &["MathRecognizer~"] },
        },
        Tweak {
            id: "openssh_client_off",
            name: "OpenSSH Client removed",
            desc: "Removes the command-line ssh tool for developers. Keep it if you use ssh, or git with ssh keys (for example for GitHub). Optional; takes a minute.",
            category: Category::Features,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::WinFeaturesOff { features: &[], caps: &["OpenSSH.Client~"] },
        },
        Tweak {
            id: "recall_feature_off",
            name: "Recall feature removed",
            desc: "Removes the Recall feature itself from Windows, not just switched off (the \"Recall and Click to Do off\" switch only blocks it). Recall only exists on some Windows 11 builds and Copilot+ PCs; on other PCs this shows \"Not needed\". Optional; finishes after a restart.",
            category: Category::Features,
            impact: Impact::Minimal,
            restart: true,
            recommended: false,
            detect: None,
            kind: Kind::WinFeaturesOff { features: &["Recall"], caps: &[] },
        },
        Tweak {
            id: "bitlocker_off",
            name: "Drive encryption (BitLocker) off",
            desc: "Windows 11 often encrypts the system drive in software, and Tom's Hardware measured up to 45% slower random writes with it on a fast SSD. This decrypts the drive in the background (the PC stays usable; it can take a while). The cost: if the PC is stolen, the files on the drive can be read. Only offered when your drive uses Windows' software encryption. Switching back opens Windows' own encryption settings, so your recovery key gets saved properly. Optional.",
            category: Category::Storage,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::BitLockerOff,
        },
        Tweak {
            id: "reserved_storage_off",
            name: "Reserved storage off",
            desc: "Windows keeps about 7 GB of your system drive reserved for updates. This gives that space back. Disk space only, no speed. Can't be changed while an update is waiting to install. Optional.",
            category: Category::Storage,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::ReservedStorageOff,
        },
        Tweak {
            id: "ads_off",
            name: "Ads, suggestions and auto-installed apps off",
            desc: "Stops Windows from silently installing promoted apps and games, and removes suggestions in Start, Settings, the lock screen (fun facts), tips notifications, the welcome experience after updates, Microsoft account nags on Start and ads in File Explorer.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "SilentInstalledAppsEnabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "SystemPaneSuggestionsEnabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "SoftLandingEnabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "SubscribedContent-310093Enabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "SubscribedContent-338387Enabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "SubscribedContent-338388Enabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "SubscribedContent-338389Enabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "SubscribedContent-338393Enabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "SubscribedContent-353694Enabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "SubscribedContent-353696Enabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "RotatingLockScreenOverlayEnabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", name: "Start_IrisRecommendations", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", name: "Start_AccountNotifications", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", name: "ShowSyncProviderNotifications", on: d(0), default_off: d(1), when_missing: d(1) },
            ]),
        },
        Tweak {
            id: "location_off",
            name: "Location services off",
            desc: "Windows and apps stop looking up where you are. On Wi-Fi, location lookups make the adapter scan for nearby networks, which can cause short ping spikes in online games. Weather, Maps and Find my device lose your location. Matters mostly on Wi-Fi. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location", name: "Value", on: Val::Str("Deny".into()), default_off: Val::Str("Allow".into()), when_missing: Val::Str("Allow".into()) }]),
        },
        Tweak {
            id: "adid_off",
            name: "Advertising ID and tailored experiences off",
            desc: "Apps can no longer use your advertising ID for personalized ads, Microsoft no longer uses your diagnostic data for tailored tips and offers, and websites don't get your language list.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", name: "Enabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\Privacy", name: "TailoredExperiencesWithDiagnosticDataEnabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Control Panel\International\User Profile", name: "HttpAcceptLanguageOptOut", on: d(1), default_off: d(0), when_missing: d(0) },
            ]),
        },
        Tweak {
            id: "typing_feedback_off",
            name: "Typing, inking data and feedback prompts off",
            desc: "Windows stops collecting what you type and write to \"improve\" recognition, stops harvesting contacts for it, and never asks for feedback.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Input\TIPC", name: "Enabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\InputPersonalization", name: "RestrictImplicitInkCollection", on: d(1), default_off: d(0), when_missing: d(0) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\InputPersonalization", name: "RestrictImplicitTextCollection", on: d(1), default_off: d(0), when_missing: d(0) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\InputPersonalization\TrainedDataStore", name: "HarvestContacts", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Siuf\Rules", name: "NumberOfSIUFInPeriod", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "activity_off",
            name: "Activity history off",
            desc: "Windows stops recording which apps, files and websites you use and never uploads that history to Microsoft.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\System", name: "EnableActivityFeed", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\System", name: "PublishUserActivities", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\System", name: "UploadUserActivities", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "recall_off",
            name: "Recall and Click to Do off",
            desc: "Microsoft's official Windows AI policies (Windows 11 24H2 and newer): Recall can't be enabled or save screen snapshots, and Click to Do is off. Recall takes a snapshot of your screen every few seconds on Copilot+ PCs, which costs CPU, disk and privacy. Harmless on PCs without Recall. If Recall was installed, it is removed after a restart.",
            category: Category::Privacy,
            impact: Impact::Medium,
            restart: false,
            recommended: true,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", name: "AllowRecallEnablement", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", name: "DisableAIDataAnalysis", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKCU, path: r"Software\Policies\Microsoft\Windows\WindowsAI", name: "DisableAIDataAnalysis", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKCU, path: r"Software\Policies\Microsoft\Windows\WindowsAI", name: "DisableClickToDo", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "system_ai_models_off",
            name: "Apps can't use Windows' AI models",
            desc: "Windows policy (Settings > Privacy > Text and image generation): apps can't load Windows' built-in on-device AI models, so those models don't take up RAM and graphics memory while an app uses them. Apps that need them lose their AI features. Optional.",
            category: Category::Privacy,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", name: "LetAppsAccessSystemAIModels", on: d(2), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "web_search_off",
            name: "Bing web results in Start search off",
            desc: "Start menu search only finds things on your PC: no Bing web results, no search highlights, and no searching through your OneDrive, Outlook or work account content online (Settings > Privacy > Search permissions > Cloud content search). Searching gets faster and sends nothing online. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKCU, path: r"Software\Policies\Microsoft\Windows\Explorer", name: "DisableSearchBoxSuggestions", on: d(1), default_off: Val::Missing, when_missing: Val::Missing },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\SearchSettings", name: "IsDynamicSearchBoxEnabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\SearchSettings", name: "IsMSACloudSearchEnabled", on: d(0), default_off: d(1), when_missing: d(1) },
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\SearchSettings", name: "IsAADCloudSearchEnabled", on: d(0), default_off: d(1), when_missing: d(1) },
            ]),
        },
        Tweak {
            id: "explorer_cloud_files_off",
            name: "No Office.com files in File Explorer",
            desc: "File Explorer's Home page stops loading your recent and recommended files from Office.com and OneDrive online, so Home opens faster and sends nothing online. Your own recent files on this PC still show. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", name: "ShowCloudFilesInQuickAccess", on: d(0), default_off: d(1), when_missing: d(1) },
            ]),
        },
        Tweak {
            id: "online_tips_off",
            name: "No online tips in Settings",
            desc: "Windows policy: the Settings app stops downloading tips and help content from Microsoft. Settings itself works the same. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKLM, path: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer", name: "AllowOnlineTips", on: d(0), default_off: Val::Missing, when_missing: Val::Missing },
            ]),
        },
        Tweak {
            id: "restart_apps_off",
            name: "Apps aren't reopened after a restart",
            desc: "Windows stops reopening the apps you had open when you restart or sign in again (Settings > Accounts > Sign-in options), so the first minute after a restart stays light. Windows 11 usually has this off already; then it shows as on. Optional.",
            category: Category::Privacy,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![
                RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows NT\CurrentVersion\Winlogon", name: "RestartApps", on: d(0), default_off: Val::Missing, when_missing: d(0) },
            ]),
        },
        Tweak {
            id: "black_desktop",
            name: "Desktop background: solid black",
            desc: "Removes the wallpaper picture (also slideshows and Windows Spotlight) and sets a plain black desktop. Windows no longer keeps a wallpaper image in graphics memory and never redraws or recolours the desktop for a picture change. A fullscreen game doesn't draw the desktop, so this is about the leanest possible Windows, not about measurable FPS. Switching it back restores your picture and colour (a slideshow or Spotlight may need a sign-out to start again). Optional.",
            category: Category::Visual,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::BlackDesktop,
        },
        Tweak {
            id: "visual_min",
            name: "Visual effects: absolute minimum (plain fonts, no thumbnails)",
            desc: "Everything that \"Visual effects: performance mode\" still keeps for looks goes too: no font smoothing (text looks blocky), no menu and tooltip fades, no shadow under the mouse pointer, and Explorer shows icons instead of picture and video thumbnails. This is Windows' \"Adjust for best performance\" in full. Looks clearly worse; saves a little desktop and Explorer work, no measurable FPS in a fullscreen game. Optional.",
            category: Category::Visual,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::VisualMin,
        },
        Tweak {
            id: "dynamic_lighting_off",
            name: "Windows doesn't drive RGB lighting",
            desc: "With Dynamic Lighting on (Settings > Personalization), Windows itself keeps sending lighting effects to supported RGB keyboards, mice and headsets in the background. This switches it off; the devices keep their own lighting or follow their maker's app. Optional: leave it alone if you set your RGB colours in Windows Settings.",
            category: Category::Visual,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKCU, path: r"Software\Microsoft\Lighting", name: "AmbientLightingEnabled", on: d(0), default_off: d(1), when_missing: d(1) }]),
        },
        Tweak {
            id: "slideshow_paused",
            name: "Wallpaper slideshow paused (plugged in)",
            desc: "Only matters if your desktop background is a slideshow: every time the picture changes, Windows redraws the desktop and, with automatic accent colour, recolours the whole interface, which can show up as a short hitch in a running game. This pauses the slideshow through Windows' own power setting; the current picture stays. Optional.",
            category: Category::Visual,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::PowerSetting { sub: "0d7dbae2-4294-402a-ba8e-26777e8488cd", settings: &["309dce9b-bef4-4119-9921-a851fb12f0f4"], on: 1, default_off: 0 },
        },
        Tweak {
            id: "visual_fx_performance",
            name: "Visual effects: performance mode (keeps smooth fonts)",
            desc: "Like \"Adjust for best performance\" in System Properties, but font smoothing and thumbnails stay on: no window contents while dragging, no menu and combo box animations, no smooth list scrolling, no selection fade, no tooltip animation, no shadows under windows, no Peek, no taskbar animations, no list shadows. Applied live through Windows' own settings call; the taskbar and list parts follow after signing out. Window open/close animations belong to the separate \"No animations\" boost, so the two never overlap. Less desktop compositing work in the background; the effect while a fullscreen game runs is small. Optional.",
            category: Category::Visual,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::VisualFx,
        },
        Tweak {
            id: "animations_off",
            name: "Windows animations off",
            desc: "No window and menu animations: Alt+Tab and opening or minimizing windows feel instant. Purely visual, no effect on in-game FPS. Optional.",
            category: Category::Visual,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::AnimationsOff,
        },
        Tweak {
            id: "menu_delay_fast",
            name: "Menus open without delay",
            desc: "Windows waits 400 ms before a submenu opens when you point at it. This makes submenus (right-click menus, Start, classic menus) open right away. Only changes how fast menus react, nothing else. Takes effect for newly started apps or after signing in again. Optional.",
            category: Category::Visual,
            impact: Impact::Minimal,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKCU, path: r"Control Panel\Desktop", name: "MenuShowDelay", on: Val::Str("0".into()), default_off: Val::Str("400".into()), when_missing: Val::Str("400".into()) }]),
        },
        Tweak {
            id: "transparency_off",
            name: "Transparency effects off",
            desc: "Solid taskbar, Start menu and window backgrounds. Saves a little GPU work on the desktop, mostly noticeable on weaker graphics. Optional.",
            category: Category::Visual,
            impact: Impact::Low,
            restart: false,
            recommended: false,
            detect: None,
            kind: Kind::Reg(vec![RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", name: "EnableTransparency", on: d(0), default_off: d(1), when_missing: d(1) }]),
        },
    ]
}

// ---------------- backup ----------------

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Backup {
    /// "tweak|root|path|name" -> original value
    pub reg: BTreeMap<String, Val>,
    /// network boosts waiting for the next restart (they would reconnect the internet now)
    pub net_queue: Vec<String>,
    /// tweak id -> original "Key=Value" entry value (None = entry did not exist)
    pub dx: BTreeMap<String, Option<String>>,
    /// (exe path, original value) - v0.1-0.3 single exe
    pub gpu: Option<(String, Val)>,
    /// exe path -> original value (all THE FINALS exe files)
    pub gpu_multi: BTreeMap<String, Val>,
    /// previous active power plan GUID
    pub power_prev: Option<String>,
    /// GUID of the plan Floppa Boost created
    pub power_ours: Option<String>,
    /// power mode overlay GUID before Floppa Boost set "Best performance"
    pub power_mode_prev: Option<String>,
    /// tweak id -> (power plan GUID, original plugged-in index)
    pub power_settings: BTreeMap<String, (String, u32)>,
    /// original Sticky / Filter / Toggle Keys flags
    pub access: Option<[u32; 3]>,
    /// hibernation was on before Floppa Boost switched it off
    pub hibernate_was_on: Option<bool>,
    /// handwriting language features Floppa Boost removed (Some = removed by Floppa Boost)
    pub handwriting_caps: Option<Vec<String>>,
    /// Windows features / capabilities Floppa Boost removed: "boost id|f:FeatureName" or "boost id|c:Capability~Full~Name"
    #[serde(default)]
    pub win_features: Vec<String>,
    /// BitLocker was on before (its encryption method), Floppa Boost decrypted the system drive
    #[serde(default)]
    pub bitlocker_was: Option<String>,
    /// reserved storage was on before Floppa Boost switched it off
    #[serde(default)]
    pub reserved_was_on: Option<bool>,
    /// Defender exclusions Floppa Boost added (only these are removed again)
    pub defender_added: Vec<String>,
    /// animations were on before (client area, window)
    pub animations: Option<(bool, bool)>,
    /// adapters where Floppa Boost switched off "allow the computer to turn off this device"
    pub net_powersave: Vec<String>,
    /// (adapter, registry keyword, old value) for EEE / Green Ethernet
    pub eee: Vec<(String, String, String)>,
    /// old DisableDeleteNotify value
    pub trim_old: Option<u32>,
    /// service name -> original start type (2 auto, 3 manual, 4 disabled)
    pub services: BTreeMap<String, u32>,
    /// scheduled tasks Floppa Boost disabled: "path|name"
    pub tasks: Vec<String>,
    /// Defender before: (low CPU priority, average CPU load factor)
    pub defender_scan: Option<(bool, u32)>,
    /// adapters where Floppa Boost turned RSS on
    pub rss: Vec<String>,
    /// old disablelastaccess value
    pub last_access_old: Option<u32>,
    /// old TCP auto-tuning level (disabled, highlyrestricted, restricted, experimental)
    pub tcp_autotune_old: Option<String>,
    /// compatibility flags removed from THE FINALS: "HKCU|<exe path>" -> old value
    pub compat: BTreeMap<String, Val>,
    /// Wi-Fi roaming values before Floppa Boost: (adapter, keyword, old value)
    pub wifi_roam: Vec<(String, String, String)>,
    /// Wi-Fi MIMO power save mode before Floppa Boost: (adapter, keyword, old value)
    pub wifi_mimo: Vec<(String, String, String)>,
    /// Wi-Fi preferred band before Floppa Boost: (adapter, keyword, old value)
    pub wifi_band: Vec<(String, String, String)>,
    /// "Do not use NLA" before the QoS tweak (Some(Missing) = didn't exist)
    pub qos_nla: Option<Val>,
    /// process exclusions Floppa Boost added (full exe paths)
    pub defender_proc_added: Vec<String>,
    /// checksum offload values before Floppa Boost: (adapter, keyword, old value)
    pub checksum: Vec<(String, String, String)>,
    /// interrupt moderation values before Floppa Boost: (adapter, keyword, old value)
    pub intmod: Vec<(String, String, String)>,
    /// visual effects before Floppa Boost: the VFX_SPI effects in order, then "show window contents while dragging"
    pub visual_fx: Option<Vec<bool>>,
    /// before "absolute minimum": menu fade, tooltip fade, cursor shadow, font smoothing
    pub visual_min: Option<Vec<bool>>,
    /// desktop before "solid black": (wallpaper path, background colour "r g b", BackgroundType)
    pub black_desktop: Option<(String, String, Option<u32>)>,
    /// devices (WMI instance names) where Floppa Boost switched device power saving off
    pub device_power: Vec<String>,
    /// network buffer sizes before Floppa Boost: (adapter, keyword, old value)
    pub nic_buffers: Vec<(String, String, String)>,
    /// program services switched to Manual in the Startup tab: service name -> start mode before ("auto" / "delayed-auto")
    pub bg_services: std::collections::HashMap<String, String>,
    /// program scheduled tasks switched off in the Startup tab ("task path|task name")
    pub bg_tasks: Vec<String>,
    /// preinstalled apps Floppa Boost removed (package names, see apps.rs)
    pub removed_apps: Vec<String>,
    /// adapters, devices or tasks that Windows or a driver refused to change: "tweak id|item".
    /// They are left out of the boost's status, so it doesn't stay "can be optimized" forever.
    pub refused: Vec<String>,
    /// 0.56.0 only: AMD driver settings before Floppa Boost changed them (tweak id -> old value).
    /// The AMD driver boosts were removed in 0.57.0; entries here are restored once and then dropped.
    pub adlx: std::collections::HashMap<String, i32>,
    /// MMAgent features Floppa Boost switched off ("MemoryCompression", "PageCombining")
    pub mmagent_off: Vec<String>,
    /// flow control values before Floppa Boost: (adapter, keyword, old value)
    pub flow_ctl: Vec<(String, String, String)>,
    /// Floppa Boost switched UDP receive coalescing off (switching back restores Windows' default)
    pub uro_changed: bool,
    /// RSS base processor before Floppa Boost: (adapter, old base number as text)
    pub rss_base: Vec<(String, String)>,
    /// adapters that had TCP RSC enabled before Floppa Boost (revert re-enables)
    pub rsc: Vec<String>,
    /// large send offload values before Floppa Boost: (adapter, keyword, old value)
    pub lso: Vec<(String, String, String)>,
    pub coalescing: Vec<(String, String, String)>,
    /// Steam overlay for THE FINALS before Floppa Boost: (localconfig.vdf path, old value; empty = not set)
    pub steam_overlay: Vec<(String, String)>,
    /// RSS queue counts before Floppa Boost: (adapter, keyword, old value)
    pub rss_queues: Vec<(String, String, String)>,
}

/// writes through a temporary file, so a crash or power loss never leaves half a file
fn write_atomic(path: &std::path::Path, data: &[u8]) {
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, data).is_ok() {
        let _ = std::fs::rename(tmp, path);
    }
}

fn data_dir() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| ".".into()).join("FloppaBoost")
}

impl Backup {
    /// The backup holds the user's original values, so it must never be lost: a file that can't be read
    /// is set aside (never overwritten) and the copy from before the last save is used instead.
    pub fn load() -> Self {
        let dir = data_dir();
        let main = dir.join("backup.json");
        let prev = dir.join("backup.prev.json");
        let read = |p: &std::path::Path| std::fs::read(p).ok().and_then(|b| serde_json::from_slice::<Self>(&b).ok());
        let mut b = match read(&main) {
            Some(b) => b,
            None if main.exists() => {
                let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
                let _ = std::fs::rename(&main, dir.join(format!("backup.unreadable-{ts}.json")));
                let b = read(&prev).unwrap_or_default();
                log_change(&format!("backup.json couldn't be read; it was kept as backup.unreadable-{ts}.json and the previous copy was used"));
                b.save();
                b
            }
            None => Self::default(),
        };
        b.restore_retired();
        b
    }

    /// Tweaks that were removed from Floppa Boost: put the user's original value back once.
    fn restore_retired(&mut self) {
        if !self.adlx.is_empty() {
            let ids: Vec<String> = self.adlx.keys().cloned().collect();
            for id in ids {
                let name = match id.as_str() {
                    "amd_chill_off" => "chill",
                    "amd_vsync_app" => "vsync",
                    "amd_frtc_off" => "frtc",
                    "amd_esync_off" => "esync",
                    "amd_antilag_on" => "antilag",
                    _ => "",
                };
                let old = self.adlx[&id];
                // an entry that cannot be restored stays in the backup and is tried again at the next start
                if name.is_empty() || adlx_set(name, old).is_ok() {
                    self.adlx.remove(&id);
                    log_change(&format!("Removed AMD driver boost \"{id}\": your original driver setting was restored"));
                }
            }
            self.save();
        }
        // 0.63.0 only: non-gaming updaters (Office, Adobe, Dropbox, Opera, Firefox) taken back out at the user's request
        let retired_workers: Vec<String> = self.reg.keys().filter(|k| k.starts_with("background_workers_low|") && RETIRED_WORKERS.iter().any(|e| k.contains(&format!(r"\{e}\PerfOptions|")))).cloned().collect();
        if !retired_workers.is_empty() {
            for k in &retired_workers {
                let parts: Vec<&str> = k.split('|').collect();
                if parts.len() == 4 {
                    if let Some(old) = self.reg.get(k).cloned() {
                        if reg::write(Root::HKLM, parts[2], parts[3], &old).is_ok() {
                            self.reg.remove(k);
                        }
                    }
                }
            }
            self.save();
            log_change("Background workers boost: Office, Adobe, Dropbox, Opera and Firefox updaters are back at their normal priority");
        }
        // 0.70.0-0.71.0 wrote Scheduling Category High and SFIO Priority High (Microsoft: High is for
        // pro audio and ignores Priority; SFIO Priority is not used): put the original values back
        let mmcss: Vec<String> = self.reg.keys().filter(|k| k.starts_with("mmcss_games|") && (k.ends_with("|Scheduling Category") || k.ends_with("|SFIO Priority"))).cloned().collect();
        if !mmcss.is_empty() {
            for k in &mmcss {
                let name = k.rsplit('|').next().unwrap_or_default().to_string();
                if let Some(old) = self.reg.get(k).cloned() {
                    if reg::write(Root::HKLM, MMCSS_GAMES, &name, &old).is_ok() {
                        self.reg.remove(k);
                    }
                }
            }
            self.save();
            log_change("Game threads priority boost: scheduling category back to Medium (High is meant for pro audio); priority 6 stays");
        }
        let shader: Vec<String> = self.reg.keys().filter(|k| k.starts_with("shader_cache_keep|")).cloned().collect();
        let indexer: Vec<String> = self.reg.keys().filter(|k| k.starts_with("indexer_respects_gaming|")).cloned().collect();
        let ducking: Vec<String> = self.reg.keys().filter(|k| k.starts_with("audio_ducking_off|")).cloned().collect();
        if shader.is_empty() && indexer.is_empty() && ducking.is_empty() {
            return;
        }
        for k in &ducking {
            // 0.54.0 only: removed at the user's request (not a performance setting); put the old value back
            if let Some(old) = self.reg.remove(k) {
                let _ = reg::write(Root::HKCU, r"Software\Microsoft\Multimedia\Audio", "UserDuckingPreference", &old);
            }
        }
        for k in &shader {
            if let Some(old) = self.reg.remove(k) {
                let _ = reg::write(Root::HKLM, SHADER_CACHE_HANDLER, "Autorun", &old);
            }
        }
        for k in &indexer {
            // 0.52.0 only: Windows protects this key from administrators, so the write normally never happened
            if let Some(old) = self.reg.remove(k) {
                let _ = reg::write(Root::HKLM, r"SOFTWARE\Microsoft\Windows Search\Gather\Windows\SystemIndex", "RespectPowerModes", &old);
            }
        }
        self.save();
        if !shader.is_empty() {
            log_change("Removed tweak \"Keep the DirectX shader cache during automatic cleanup\": original setting restored");
        }
        if !ducking.is_empty() {
            log_change("Removed tweak \"Game sound stays at full volume during voice calls\": original setting restored");
        }
        if !indexer.is_empty() {
            log_change("Removed tweak \"Search indexing pauses while you game\": Windows does not let apps change this setting");
        }
    }
    pub fn save(&self) {
        let dir = data_dir();
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(j) = serde_json::to_vec_pretty(self) {
            let tmp = dir.join("backup.tmp");
            if std::fs::write(&tmp, j).is_ok() {
                let main = dir.join("backup.json");
                // one step back, in case a later file is ever damaged
                let _ = std::fs::copy(&main, dir.join("backup.prev.json"));
                let _ = std::fs::rename(tmp, main);
            }
        }
    }
    pub fn is_refused(&self, id: &str, item: &str) -> bool {
        let k = format!("{id}|{item}");
        self.refused.contains(&k)
    }
    fn refuse(&mut self, id: &str, item: &str) {
        let k = format!("{id}|{item}");
        if !self.refused.contains(&k) {
            self.refused.push(k);
        }
    }
    pub fn refused_count(&self, id: &str) -> usize {
        let p = format!("{id}|");
        self.refused.iter().filter(|r| r.starts_with(&p)).count()
    }
    pub fn clear_refused(&mut self, id: &str) {
        let p = format!("{id}|");
        self.refused.retain(|r| !r.starts_with(&p));
    }
    pub fn has(&self, id: &str) -> bool {
        let p = format!("{id}|");
        self.reg.keys().any(|k| k.starts_with(&p))
            || self.dx.contains_key(id)
            || (id == "finals_gpu" && (self.gpu.is_some() || !self.gpu_multi.is_empty()))
            || (id == "power_plan" && self.power_prev.is_some())
            || self.power_settings.contains_key(id)
            || self.power_settings.keys().any(|k| k.starts_with(&format!("{id}|")))
            || (id == "power_mode_best" && self.power_mode_prev.is_some())
            || (id == "access_shortcuts_off" && self.access.is_some())
            || (id == "hibernate_off" && self.hibernate_was_on.is_some())
            || (id == "handwriting_off" && self.handwriting_caps.is_some())
            || self.win_features.iter().any(|k| k.starts_with(&p))
            || (id == "bitlocker_off" && self.bitlocker_was.is_some())
            || (id == "reserved_storage_off" && self.reserved_was_on.is_some())
            || all_cached().iter().find(|t| t.id == id).is_some_and(|t| match t.kind {
                Kind::ServicesOff { names, .. } => names.iter().any(|n| self.services.contains_key(*n)),
                Kind::ServiceOff(n) => self.services.contains_key(n),
                Kind::MmAgentOff(n) => self.mmagent_off.iter().any(|x| x == n),
                Kind::FlowControlOff => !self.flow_ctl.is_empty(),
                Kind::LsoOff => !self.lso.is_empty(),
                Kind::PacketCoalescingOff => !self.coalescing.is_empty(),
                Kind::SteamOverlayFinals => !self.steam_overlay.is_empty(),
                Kind::RssQueuesMax => !self.rss_queues.is_empty(),
                Kind::UroOff => self.uro_changed,
                Kind::RssBaseCpu(_) => !self.rss_base.is_empty(),
                Kind::RscOff => !self.rsc.is_empty(),
                _ => false,
            })
            || (id == "defender_exclusion" && !self.defender_added.is_empty())
            || (id == "animations_off" && self.animations.is_some())
            || (id == "net_powersave_off" && !self.net_powersave.is_empty())
            || (id == "eee_off" && !self.eee.is_empty())
            || (id == "trim_on" && self.trim_old.is_some())
            || (id == "diagtrack_off" && self.services.contains_key("DiagTrack"))
            || (id == "search_indexing_off" && self.services.contains_key("WSearch"))
            || (id == "sysmain_off" && self.services.contains_key("SysMain"))
            || (id == "maps_service_off" && self.services.contains_key("MapsBroker"))
            || (id == "ai_fabric_off" && self.services.contains_key("WSAIFabricSvc"))
            || (id == "pca_service_off" && self.services.contains_key("PcaSvc"))
            || (id == "autoplay_service_off" && self.services.contains_key("ShellHWDetection"))
            || (id == "spooler_off" && self.services.contains_key("Spooler"))
            || (id == "mail_sync_off" && self.services.contains_key("OneSyncSvc"))
            || (id == "link_tracking_off" && self.services.contains_key("TrkWks"))
            || (id == "telemetry_tasks_off" && self.tasks.iter().any(|k| !is_diag_task(k) && !is_maint_task(k) && !is_extra_task(k) && !is_office_task(k)))
            || (id == "office_telemetry_off" && self.tasks.iter().any(|k| is_office_task(k)))
            || (id == "extra_tasks_off" && self.tasks.iter().any(|k| is_extra_task(k)))
            || (id == "maintenance_heavy_off" && self.tasks.iter().any(|k| is_maint_task(k)))
            || (id == "diag_tasks_off" && self.tasks.iter().any(|k| is_diag_task(k)))
            || (id == "defender_light" && self.defender_scan.is_some())
            || (id == "rss_on" && !self.rss.is_empty())
            || (id == "last_access_off" && self.last_access_old.is_some())
            || (id == "tcp_autotune" && self.tcp_autotune_old.is_some())
            || (id == "finals_compat_clean" && !self.compat.is_empty())
            || (id == "wifi_roam_low" && !self.wifi_roam.is_empty())
            || (id == "wifi_mimo_no_smps" && !self.wifi_mimo.is_empty())
            || (id == "wifi_fast_band" && !self.wifi_band.is_empty())
            || (id == "qos_finals" && self.qos_nla.is_some())
            || (id == "defender_process" && !self.defender_proc_added.is_empty())
            || (id == "checksum_on" && !self.checksum.is_empty())
            || (id == "intmod_off" && !self.intmod.is_empty())
            || (id == "visual_fx_performance" && self.visual_fx.is_some())
            || (id == "visual_min" && self.visual_min.is_some())
            || (id == "black_desktop" && self.black_desktop.is_some())
            || (id == "device_powersave_off" && !self.device_power.is_empty())
            || (id == "nic_buffers_max" && !self.nic_buffers.is_empty())
    }
}

const TCPIP6_PARAMS: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters";

const MMCSS_GAMES: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";

const RETIRED_WORKERS: [&str; 5] = ["OfficeClickToRun.exe", "AdobeARM.exe", "DropboxUpdate.exe", "opera_autoupdate.exe", "maintenanceservice.exe"];

fn reg_key(id: &str, r: &RegSet) -> String {
    format!("{id}|{:?}|{}|{}", r.root, r.path, r.name)
}

// ---------------- DirectX global settings string ----------------

/// Auto HDR counts as off when the key is missing (Windows default) or set to 0
fn auto_hdr_off() -> bool {
    !dx_get().iter().any(|(k, v)| k == "AutoHDREnable" && v.trim() != "0")
}

/// "Key=Value;Key=Value;" strings of Windows' graphics settings (global and per app)
fn dx_parse(s: &str) -> Vec<(String, String)> {
    s.split(';')
        .filter(|p| !p.trim().is_empty())
        .map(|p| {
            let mut it = p.splitn(2, '=');
            (it.next().unwrap_or("").trim().to_string(), it.next().unwrap_or("").trim().to_string())
        })
        .collect()
}

/// a per-app graphics string with one key set; the app's other settings (Auto HDR, windowed
/// optimizations, ...) stay as they are
fn dx_merge(old: &str, key: &str, val: &str) -> String {
    let mut parts = dx_parse(old);
    parts.retain(|(k, _)| !k.eq_ignore_ascii_case(key));
    parts.push((key.to_string(), val.to_string()));
    parts.iter().map(|(k, v)| format!("{k}={v};")).collect()
}

fn dx_get() -> Vec<(String, String)> {
    match reg::read(Root::HKCU, DX_KEY, "DirectXUserGlobalSettings") {
        Val::Str(s) => dx_parse(&s),
        _ => vec![],
    }
}

fn dx_set(key: &str, val: Option<&str>) -> Result<(), String> {
    let mut parts = dx_get();
    parts.retain(|(k, _)| k != key);
    if let Some(v) = val {
        parts.push((key.to_string(), v.to_string()));
    }
    let s: String = parts.iter().map(|(k, v)| format!("{k}={v};")).collect();
    reg::write(Root::HKCU, DX_KEY, "DirectXUserGlobalSettings", &if s.is_empty() { Val::Missing } else { Val::Str(s) })
}

// ---------------- THE FINALS location ----------------

/// Exe files of THE FINALS, relative to the game folder. The game changed its layout over time:
/// older builds: Discovery\Binaries\Win64\Discovery.exe; current builds (2026): a small
/// Discovery.exe in the main folder plus Discovery-d.exe (DirectX 12) and Discovery-e.exe.
pub const FINALS_EXES: &[&str] = &[
    r"Discovery.exe",
    r"Discovery\Binaries\Win64\Discovery.exe",
    r"Discovery\Binaries\Win64\Discovery-d.exe",
    r"Discovery\Binaries\Win64\Discovery-e.exe",
];

/// All THE FINALS exe files that exist in a game folder.
const COMPAT_KEY: &str = r"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";

/// compatibility flags that hurt or do nothing on a modern DX12 game
fn harmful_compat(flag: &str) -> bool {
    let f = flag.to_uppercase();
    f.starts_with("WIN") || f.starts_with("VISTA") || f.starts_with("NT4") || f == "DISABLEDXMAXIMIZEDWINDOWEDMODE" || f == "256COLOR" || f == "16BITCOLOR" || f == "640X480" || f == "DISABLETHEMES" || f == "FAULTTOLERANTHEAP"
}

/// entries for exes in THE FINALS' folder that carry harmful flags: (root, value name, old data, data without those flags)
fn compat_entries(folder: &std::path::Path) -> Vec<(Root, String, String, String)> {
    let prefix = folder.to_string_lossy().to_lowercase();
    let mut out = Vec::new();
    for root in [Root::HKCU, Root::HKLM] {
        for (name, val) in reg::values(root, COMPAT_KEY) {
            let Val::Str(data) = val else { continue };
            if !name.to_lowercase().starts_with(&prefix) {
                continue;
            }
            let flags: Vec<&str> = data.split_whitespace().collect();
            if !flags.iter().any(|f| harmful_compat(f)) {
                continue;
            }
            let kept: Vec<&str> = flags.into_iter().filter(|f| !harmful_compat(f)).collect();
            out.push((root, name, data.clone(), kept.join(" ")));
        }
    }
    out
}

/// cached for a few seconds: the THE FINALS tab draws this every frame
pub fn finals_exes_in(folder: &std::path::Path) -> Vec<String> {
    static C: std::sync::Mutex<Option<(PathBuf, std::time::Instant, Vec<String>)>> = std::sync::Mutex::new(None);
    if let Ok(c) = C.lock() {
        if let Some((p, t, v)) = c.as_ref() {
            if p == folder && t.elapsed() < std::time::Duration::from_secs(5) {
                return v.clone();
            }
        }
    }
    let v = finals_exes_scan(folder);
    if let Ok(mut c) = C.lock() {
        *c = Some((folder.to_path_buf(), std::time::Instant::now(), v.clone()));
    }
    v
}

fn finals_exes_scan(folder: &std::path::Path) -> Vec<String> {
    FINALS_EXES
        .iter()
        .map(|r| folder.join(r))
        .filter(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

/// Turns what the user typed (game folder, any exe inside it, quotes) into the game folder.
pub fn finals_folder_from_input(input: &str) -> Option<PathBuf> {
    let p = PathBuf::from(input.trim().trim_matches('"'));
    let mut cur: Option<&std::path::Path> = Some(p.as_path());
    // walk up until a folder contains THE FINALS' exe files
    while let Some(c) = cur {
        if c.is_dir() && !finals_exes_in(c).is_empty() {
            return Some(c.to_path_buf());
        }
        cur = c.parent();
    }
    None
}

fn steam_libraries() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for (root, path, name) in [
        (Root::HKCU, r"Software\Valve\Steam", "SteamPath"),
        (Root::HKLM, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
        (Root::HKLM, r"SOFTWARE\Valve\Steam", "InstallPath"),
    ] {
        if let Val::Str(s) = reg::read(root, path, name) {
            let p = PathBuf::from(s.replace('/', "\\"));
            if !roots.contains(&p) {
                roots.push(p);
            }
        }
    }
    roots.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
    let mut libs: Vec<PathBuf> = Vec::new();
    for steam in roots {
        if !libs.contains(&steam) {
            libs.push(steam.clone());
        }
        if let Ok(vdf) = std::fs::read_to_string(steam.join("steamapps").join("libraryfolders.vdf")) {
            for line in vdf.lines() {
                let t = line.trim();
                if t.starts_with("\"path\"") {
                    if let Some(p) = t.split('"').nth(3) {
                        let p = PathBuf::from(p.replace("\\\\", "\\"));
                        if !libs.contains(&p) {
                            libs.push(p);
                        }
                    }
                }
            }
        }
    }
    libs
}

/// Finds THE FINALS' game folder: Steam (app 2073850, folder name from Steam's own manifest),
/// the Windows uninstall entry, then common folders on every drive.
pub fn find_finals() -> Option<PathBuf> {
    for lib in steam_libraries() {
        let apps = lib.join("steamapps");
        let mut dirs = vec!["THE FINALS".to_string(), "The Finals".to_string()];
        if let Ok(m) = std::fs::read_to_string(apps.join("appmanifest_2073850.acf")) {
            for line in m.lines() {
                let t = line.trim();
                if t.starts_with("\"installdir\"") {
                    if let Some(d) = t.split('"').nth(3) {
                        dirs.insert(0, d.to_string());
                    }
                }
            }
        }
        for d in dirs {
            let folder = apps.join("common").join(&d);
            if !finals_exes_in(&folder).is_empty() {
                return Some(folder);
            }
        }
    }
    for path in [
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Steam App 2073850",
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Steam App 2073850",
    ] {
        if let Val::Str(loc) = reg::read(Root::HKLM, path, "InstallLocation") {
            let folder = PathBuf::from(loc);
            if !finals_exes_in(&folder).is_empty() {
                return Some(folder);
            }
        }
    }
    for drive in b'C'..=b'Z' {
        let d = drive as char;
        for rel in [r"SteamLibrary\steamapps\common\THE FINALS", r"Steam\steamapps\common\THE FINALS", r"Games\SteamLibrary\steamapps\common\THE FINALS", r"Program Files\Epic Games\THEFINALS"] {
            let folder = PathBuf::from(format!("{d}:\\{rel}"));
            if !finals_exes_in(&folder).is_empty() {
                return Some(folder);
            }
        }
    }
    None
}

// ---------------- power plans ----------------

const ULTIMATE: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
const BALANCED_PLAN: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

fn powercfg(args: &[&str]) -> Result<String, String> {
    let o = crate::run::run("powercfg", args, 15)?;
    if o.ok { Ok(o.stdout) } else { Err(format!("powercfg {}: {}", args.join(" "), o.stderr)) }
}

fn find_guid(text: &str) -> Option<String> {
    // 8-4-4-4-12 hex, searched on bytes so localized output (umlauts etc.) can't break it
    let b = text.as_bytes();
    if b.len() < 36 {
        return None;
    }
    for i in 0..=b.len() - 36 {
        let c = &b[i..i + 36];
        if c.iter().enumerate().all(|(j, ch)| if [8, 13, 18, 23].contains(&j) { *ch == b'-' } else { ch.is_ascii_hexdigit() }) {
            return Some(String::from_utf8_lossy(c).to_lowercase());
        }
    }
    None
}

/// plugged-in index of one setting in the active plan.
/// /qh (query hidden) instead of /query: Windows hides some settings (e.g. USB selective suspend)
/// and /query can't read them.
fn power_setting_ac(sub: &str, setting: &str) -> Option<u32> {
    // fast path: ask Windows directly (no powercfg process)
    if let Some(v) = power_read_ac_api(sub, setting) {
        return Some(v);
    }
    // setting missing on this PC, or the API said no: let powercfg decide (cached)
    let out = cached(&format!("powercfg|{sub}|{setting}"), || powercfg(&["/qh", "SCHEME_CURRENT", sub, setting])).ok()?;
    let hex: Vec<u32> = out
        .split_whitespace()
        .filter_map(|w| w.strip_prefix("0x").and_then(|h| u32::from_str_radix(h, 16).ok()))
        .collect();
    // last two hex values are the AC and DC index
    if hex.len() >= 2 { Some(hex[hex.len() - 2]) } else { None }
}

/// Index values a list-type power setting offers, from `powercfg /qh` ("Possible Setting Index: 002").
/// Works in any Windows language: takes lines that end in ": " + exactly three digits.
fn parse_setting_indexes(out: &str) -> Vec<u32> {
    out.lines()
        .filter_map(|l| {
            let (_, last) = l.trim().rsplit_once(':')?;
            let last = last.trim();
            (last.len() == 3 && last.bytes().all(|b| b.is_ascii_digit())).then(|| last.parse().ok()).flatten()
        })
        .collect()
}

/// "use the highest index the setting offers"
const HIGHEST: u32 = u32::MAX;

/// The value to write for a driver-defined power setting, or None when this PC's driver doesn't
/// offer it (so an index the driver doesn't know is never written).
fn multi_target(sub: &str, st: &str, want: u32) -> Option<u32> {
    power_setting_ac(sub, st)?;
    let out = cached(&format!("powercfg|{sub}|{st}"), || powercfg(&["/qh", "SCHEME_CURRENT", sub, st])).unwrap_or_default();
    let idx = parse_setting_indexes(&out);
    if want == HIGHEST {
        idx.into_iter().max()
    } else if idx.is_empty() || idx.contains(&want) {
        Some(want)
    } else {
        None
    }
}

fn powrprof_raw(name: &[u8]) -> Option<unsafe extern "system" fn() -> isize> {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    static LIB: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let lib = *LIB.get_or_init(|| unsafe {
        let n: Vec<u16> = "powrprof.dll\0".encode_utf16().collect();
        LoadLibraryW(n.as_ptr()) as usize
    });
    if lib == 0 {
        return None;
    }
    unsafe { GetProcAddress(lib as _, name.as_ptr()) }
}

/// GUID of the active power plan from PowerGetActiveScheme
fn active_plan_api() -> Option<GUID> {
    type F = unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut GUID) -> u32;
    let f: F = unsafe { std::mem::transmute(powrprof_raw(b"PowerGetActiveScheme\0")?) };
    let mut p: *mut GUID = std::ptr::null_mut();
    unsafe {
        if f(std::ptr::null_mut(), &mut p) != 0 || p.is_null() {
            return None;
        }
        let g = *p;
        windows_sys::Win32::Foundation::LocalFree(p as _);
        Some(g)
    }
}

/// plugged-in value of a power setting on the active plan from PowerReadACValueIndex
fn power_read_ac_api(sub: &str, setting: &str) -> Option<u32> {
    type F = unsafe extern "system" fn(*mut core::ffi::c_void, *const GUID, *const GUID, *const GUID, *mut u32) -> u32;
    let f: F = unsafe { std::mem::transmute(powrprof_raw(b"PowerReadACValueIndex\0")?) };
    let scheme = active_plan_api()?;
    let (sg, st) = (parse_guid(sub)?, parse_guid(setting)?);
    let mut v = 0u32;
    if unsafe { f(std::ptr::null_mut(), &scheme, &sg, &st, &mut v) } == 0 { Some(v) } else { None }
}

// ---------------- accessibility shortcuts ----------------

#[repr(C)]
struct Sk {
    size: u32,
    flags: u32,
}
#[repr(C)]
struct Fk {
    size: u32,
    flags: u32,
    wait: u32,
    delay: u32,
    repeat: u32,
    bounce: u32,
}
const HOTKEYACTIVE: u32 = 0x4;

fn access_flags() -> Option<[u32; 3]> {
    use windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW;
    unsafe {
        let mut sk = Sk { size: 8, flags: 0 };
        let mut fk = Fk { size: 24, flags: 0, wait: 0, delay: 0, repeat: 0, bounce: 0 };
        let mut tk = Sk { size: 8, flags: 0 };
        if SystemParametersInfoW(0x3A, 8, &mut sk as *mut _ as *mut _, 0) == 0
            || SystemParametersInfoW(0x32, 24, &mut fk as *mut _ as *mut _, 0) == 0
            || SystemParametersInfoW(0x34, 8, &mut tk as *mut _ as *mut _, 0) == 0
        {
            return None;
        }
        Some([sk.flags, fk.flags, tk.flags])
    }
}

/// sets the hotkey bit of all three from `want` (keeps every other bit), saved permanently
fn set_access(want: [u32; 3]) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE};
    unsafe {
        let save = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;
        let mut sk = Sk { size: 8, flags: 0 };
        let mut fk = Fk { size: 24, flags: 0, wait: 0, delay: 0, repeat: 0, bounce: 0 };
        let mut tk = Sk { size: 8, flags: 0 };
        SystemParametersInfoW(0x3A, 8, &mut sk as *mut _ as *mut _, 0);
        SystemParametersInfoW(0x32, 24, &mut fk as *mut _ as *mut _, 0);
        SystemParametersInfoW(0x34, 8, &mut tk as *mut _ as *mut _, 0);
        sk.flags = (sk.flags & !HOTKEYACTIVE) | (want[0] & HOTKEYACTIVE);
        fk.flags = (fk.flags & !HOTKEYACTIVE) | (want[1] & HOTKEYACTIVE);
        tk.flags = (tk.flags & !HOTKEYACTIVE) | (want[2] & HOTKEYACTIVE);
        let ok = SystemParametersInfoW(0x3B, 8, &mut sk as *mut _ as *mut _, save) != 0
            && SystemParametersInfoW(0x33, 24, &mut fk as *mut _ as *mut _, save) != 0
            && SystemParametersInfoW(0x35, 8, &mut tk as *mut _ as *mut _, save) != 0;
        if ok { Ok(()) } else { Err("Windows refused the keyboard accessibility change".into()) }
    }
}

/// Short-lived cache for read-only queries (PowerShell / powercfg): one status refresh asks the same
/// question several times (supported? on?), and each PowerShell start costs a few hundred ms.
/// Cleared before and after every change, so a status check never sees stale data.
type QueryCache = std::collections::HashMap<String, (std::time::Instant, Result<String, String>)>;
static QUERY_CACHE: std::sync::Mutex<Option<QueryCache>> = std::sync::Mutex::new(None);

// ---------------- AMD driver settings: removed, one-time restore only ----------------

/// Floppa Boost does not touch AMD driver settings (user rule, 2026-12-10). This exists only to put back
/// a value that version 0.56.0 changed; it is never called when the backup holds no such value.
fn adlx_set(name: &str, value: i32) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let o = crate::run::run(&exe.to_string_lossy(), &["--adlx", "set", name, &value.to_string()], 30)?;
    if o.ok && o.stdout.trim() == "ok" {
        Ok(())
    } else {
        Err(o.stdout.lines().find_map(|l| l.trim().strip_prefix("error=").map(str::to_string)).unwrap_or_else(|| "the AMD driver interface did not answer".into()))
    }
}

fn cache_clear() {
    if let Ok(mut c) = QUERY_CACHE.lock() {
        *c = None;
    }
    NET_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

fn cached(key: &str, f: impl FnOnce() -> Result<String, String>) -> Result<String, String> {
    if let Ok(c) = QUERY_CACHE.lock() {
        if let Some((t, v)) = c.as_ref().and_then(|m| m.get(key)) {
            if t.elapsed() < std::time::Duration::from_secs(5) {
                return v.clone();
            }
        }
    }
    let v = f();
    if let Ok(mut c) = QUERY_CACHE.lock() {
        c.get_or_insert_with(Default::default).insert(key.to_string(), (std::time::Instant::now(), v.clone()));
    }
    v
}

/// read-only PowerShell query, cached for a few seconds
fn psq(cmd: &str) -> Result<String, String> {
    cached(cmd, || ps(cmd))
}

fn ps(cmd: &str) -> Result<String, String> {
    let o = crate::run::ps(cmd, 25)?;
    if o.ok && o.stderr.is_empty() {
        Ok(o.stdout)
    } else {
        Err(if o.stderr.is_empty() { "Windows didn't accept it (is another antivirus active?)".into() } else { o.stderr.lines().next().unwrap_or("").to_string() })
    }
}

/// THE FINALS folder + Easy Anti-Cheat / Elytra service folders that exist
fn defender_targets(finals: &std::path::Path) -> Vec<String> {
    let mut v = vec![finals.to_string_lossy().into_owned()];
    let pf86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into());
    for extra in [format!(r"{pf86}\EasyAntiCheat_EOS"), format!(r"{pf86}\EasyAntiCheat")] {
        if std::path::Path::new(&extra).is_dir() {
            v.push(extra);
        }
    }
    v
}

/// current Defender path exclusions (registry first, PowerShell if the registry is hidden from admins)
fn defender_proc_exclusions() -> Vec<String> {
    psq("(Get-MpPreference).ExclusionProcess -join \"`n\"")
        .map(|o| o.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with("N/A")).collect())
        .unwrap_or_default()
}

fn defender_exclusions() -> Vec<String> {
    let v: Vec<String> = reg::values(Root::HKLM, r"SOFTWARE\Microsoft\Windows Defender\Exclusions\Paths").into_iter().map(|(n, _)| n).collect();
    if !v.is_empty() {
        return v;
    }
    psq("(Get-MpPreference).ExclusionPath -join \"`n\"")
        .map(|o| o.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with("N/A")).collect())
        .unwrap_or_default()
}

const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
const SPI_SETCLIENTAREAANIMATION: u32 = 0x1043;
const SPI_GETANIMATION: u32 = 0x0048;
const SPI_SETANIMATION: u32 = 0x0049;

#[repr(C)]
struct AnimInfo {
    size: u32,
    min_animate: i32,
}

/// (menu/content animations, window minimize/maximize animation)
fn animations() -> Option<(bool, bool)> {
    use windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW;
    unsafe {
        let mut ca: i32 = 0;
        let mut ai = AnimInfo { size: 8, min_animate: 0 };
        if SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut ca as *mut i32 as *mut _, 0) == 0
            || SystemParametersInfoW(SPI_GETANIMATION, 8, &mut ai as *mut AnimInfo as *mut _, 0) == 0
        {
            return None;
        }
        Some((ca != 0, ai.min_animate != 0))
    }
}

/// Visual effects switched by "Visual effects: performance mode" (SPI_GET* codes; SPI_SET* = code + 1):
/// menu animation, combo box animation, smooth list scrolling, selection fade, tooltip animation, window shadows.
/// Client-area and window animations are NOT here: they belong to the "No animations" boost.
const VFX_SPI: [u32; 6] = [0x1002, 0x1004, 0x1006, 0x1014, 0x1016, 0x1024];
const SPI_GETDRAGFULLWINDOWS: u32 = 0x0026;
const SPI_SETDRAGFULLWINDOWS: u32 = 0x0025;

/// current state of the VFX_SPI effects, then "show window contents while dragging"
fn visual_fx_state() -> Option<Vec<bool>> {
    use windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW;
    let mut v = Vec::with_capacity(VFX_SPI.len() + 1);
    unsafe {
        for code in VFX_SPI.iter().chain([SPI_GETDRAGFULLWINDOWS].iter()) {
            let mut on: i32 = 0;
            if SystemParametersInfoW(*code, 0, &mut on as *mut i32 as *mut _, 0) == 0 {
                return None;
            }
            v.push(on != 0);
        }
    }
    Some(v)
}

fn set_visual_fx(v: &[bool]) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE};
    let f = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;
    let mut ok = true;
    unsafe {
        for (i, code) in VFX_SPI.iter().enumerate() {
            let on = v.get(i).copied().unwrap_or(true);
            ok &= SystemParametersInfoW(code + 1, 0, on as usize as *mut _, f) != 0;
        }
        let drag = v.get(VFX_SPI.len()).copied().unwrap_or(true);
        ok &= SystemParametersInfoW(SPI_SETDRAGFULLWINDOWS, drag as u32, std::ptr::null_mut(), f) != 0;
    }
    if ok { Ok(()) } else { Err("Windows refused one of the visual effect changes".into()) }
}

/// "Absolute minimum" effects: menu fade, tooltip fade, cursor shadow (SPI_GET codes, SET = +1), then font smoothing
const VMIN_SPI: [u32; 3] = [0x1012, 0x1018, 0x101A];
const SPI_GETFONTSMOOTHING: u32 = 0x004A;
const SPI_SETFONTSMOOTHING: u32 = 0x004B;

fn visual_min_state() -> Option<Vec<bool>> {
    use windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW;
    let mut v = Vec::with_capacity(4);
    unsafe {
        for code in VMIN_SPI.iter().chain([SPI_GETFONTSMOOTHING].iter()) {
            let mut on: i32 = 0;
            if SystemParametersInfoW(*code, 0, &mut on as *mut i32 as *mut _, 0) == 0 {
                return None;
            }
            v.push(on != 0);
        }
    }
    Some(v)
}

fn set_visual_min(v: &[bool]) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE};
    let f = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;
    let mut ok = true;
    unsafe {
        for (i, code) in VMIN_SPI.iter().enumerate() {
            let on = v.get(i).copied().unwrap_or(true);
            ok &= SystemParametersInfoW(code + 1, 0, on as usize as *mut _, f) != 0;
        }
        let smooth = v.get(VMIN_SPI.len()).copied().unwrap_or(true);
        ok &= SystemParametersInfoW(SPI_SETFONTSMOOTHING, smooth as u32, std::ptr::null_mut(), f) != 0;
    }
    if ok { Ok(()) } else { Err("Windows refused one of the visual effect changes".into()) }
}

/// Explorer: show icons instead of picture/video thumbnails
fn icons_only_reg() -> RegSet {
    RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", name: "IconsOnly", on: d(1), default_off: d(0), when_missing: d(0) }
}

const DESKTOP_KEY: &str = r"Control Panel\Desktop";
const COLORS_KEY: &str = r"Control Panel\Colors";
const WALLPAPERS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers";

/// (wallpaper path, background colour "r g b", BackgroundType: 0 picture, 1 solid colour, 2 slideshow, 3 Spotlight)
fn desktop_state() -> Option<(String, String, Option<u32>)> {
    let wall = match reg::read(Root::HKCU, DESKTOP_KEY, "WallPaper") {
        Val::Str(s) => s,
        Val::Missing => String::new(),
        _ => return None,
    };
    let colour = match reg::read(Root::HKCU, COLORS_KEY, "Background") {
        Val::Str(s) => s,
        _ => "0 0 0".to_string(),
    };
    let kind = match reg::read(Root::HKCU, WALLPAPERS_KEY, "BackgroundType") {
        Val::Dword(v) => Some(v),
        _ => None,
    };
    Some((wall, colour, kind))
}

/// Sets the desktop background live: wallpaper file ("" = none) and solid colour "r g b".
fn set_desktop(wall: &str, colour: &str, kind: Option<u32>) -> Result<(), String> {
    use windows_sys::Win32::Graphics::Gdi::SetSysColors;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE};
    const SPI_SETDESKWALLPAPER: u32 = 0x0014;
    const COLOR_DESKTOP: i32 = 1;
    let rgb: Vec<u32> = colour.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    let (r, g, bl) = if rgb.len() == 3 { (rgb[0].min(255), rgb[1].min(255), rgb[2].min(255)) } else { (0, 0, 0) };
    reg::write(Root::HKCU, WALLPAPERS_KEY, "BackgroundType", &kind.map_or(Val::Missing, Val::Dword))?;
    reg::write(Root::HKCU, COLORS_KEY, "Background", &Val::Str(format!("{r} {g} {bl}")))?;
    let w: Vec<u16> = wall.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let colref: u32 = r | (g << 8) | (bl << 16);
        SetSysColors(1, &COLOR_DESKTOP, &colref);
        if SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, w.as_ptr() as *mut _, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) == 0 {
            return Err("Windows refused the desktop background change".into());
        }
    }
    Ok(())
}

/// Explorer-side effects (read by Explorer / DWM from the registry)
fn visual_fx_regs() -> Vec<RegSet> {
    const ADV: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    vec![
        RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects", name: "VisualFXSetting", on: d(3), default_off: d(0), when_missing: d(0) },
        RegSet { root: Root::HKCU, path: ADV, name: "TaskbarAnimations", on: d(0), default_off: d(1), when_missing: d(1) },
        RegSet { root: Root::HKCU, path: ADV, name: "ListviewAlphaSelect", on: d(0), default_off: d(1), when_missing: d(1) },
        RegSet { root: Root::HKCU, path: ADV, name: "ListviewShadow", on: d(0), default_off: d(1), when_missing: d(1) },
        RegSet { root: Root::HKCU, path: r"Software\Microsoft\Windows\DWM", name: "EnableAeroPeek", on: d(0), default_off: d(1), when_missing: d(1) },
    ]
}

fn set_animations(client: bool, window: bool) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE};
    unsafe {
        let f = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;
        let mut ai = AnimInfo { size: 8, min_animate: window as i32 };
        let ok = SystemParametersInfoW(SPI_SETCLIENTAREAANIMATION, 0, client as usize as *mut _, f) != 0
            && SystemParametersInfoW(SPI_SETANIMATION, 8, &mut ai as *mut AnimInfo as *mut _, f) != 0;
        if ok { Ok(()) } else { Err("Windows refused the animation change".into()) }
    }
}

// ---------------- Windows power mode (overlay) ----------------

use windows_sys::core::GUID;
const BEST_PERF: GUID = GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238);
const BALANCED_MODE: GUID = GUID::from_u128(0);

fn powrprof(name: &[u8]) -> Option<unsafe extern "system" fn(*mut GUID) -> u32> {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    unsafe {
        let n: Vec<u16> = "powrprof.dll\0".encode_utf16().collect();
        let lib = LoadLibraryW(n.as_ptr());
        if lib.is_null() {
            return None;
        }
        GetProcAddress(lib, name.as_ptr()).map(|f| std::mem::transmute(f))
    }
}

/// Current power mode (plugged in). Reads what Settings itself stores (registry), then the
/// Windows 11 power mode API, then the older overlay API.
fn power_mode() -> Option<GUID> {
    if let Val::Str(g) = reg::read(Root::HKLM, r"SYSTEM\CurrentControlSet\Control\Power\User\PowerSchemes", "ActiveOverlayAcPowerScheme") {
        if let Some(g) = parse_guid(&g) {
            return Some(g);
        }
    }
    if let Some(f) = powrprof(b"PowerGetUserConfiguredACPowerMode\0") {
        let mut g = BALANCED_MODE;
        if unsafe { f(&mut g) } == 0 {
            return Some(g);
        }
    }
    let f = powrprof(b"PowerGetEffectiveOverlayScheme\0")?;
    let mut g = BALANCED_MODE;
    if unsafe { f(&mut g) } == 0 { Some(g) } else { None }
}

/// Sets the power mode with the Windows 11 API (plugged in), and the older overlay API so the
/// change is live immediately on every build.
fn set_power_mode(g: &GUID) -> Result<(), String> {
    let mut ok = false;
    if let Some(f) = powrprof(b"PowerSetUserConfiguredACPowerMode\0") {
        let mut x = *g;
        ok |= unsafe { f(&mut x) } == 0;
    }
    if let Some(f) = powrprof(b"PowerSetActiveOverlayScheme\0") {
        let mut x = *g;
        ok |= unsafe { f(&mut x) } == 0;
    }
    if !ok {
        return Err("Windows only allows the power mode on the Balanced power plan".into());
    }
    // verify: some builds accept the call but keep the old mode
    match power_mode() {
        Some(now) if guid_str(&now) == guid_str(g) => Ok(()),
        Some(now) => Err(format!("Windows accepted it but still reports power mode {}. Set it in Settings > System > Power instead.", guid_str(&now))),
        None => Ok(()),
    }
}

fn guid_str(g: &GUID) -> String {
    format!("{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{}", g.data1, g.data2, g.data3, g.data4[0], g.data4[1], g.data4[2..].iter().map(|b| format!("{b:02x}")).collect::<String>())
}

fn parse_guid(s: &str) -> Option<GUID> {
    let h: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    u128::from_str_radix(&h, 16).ok().map(GUID::from_u128)
}

// ---------------- CPU ----------------

/// read once: the CPU doesn't change while the app runs
pub fn cpu_name() -> String {
    static C: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    C.get_or_init(|| match reg::read(Root::HKLM, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString") {
        Val::Str(s) => s.trim().to_string(),
        _ => String::new(),
    })
    .clone()
}

/// AMD Ryzen X3D with two chiplets (only one has the 3D V-Cache): AMD's driver parks the other
/// chiplet during games, so forcing all cores awake / Ultimate Performance can make games slower.
pub fn dual_ccd_x3d() -> bool {
    let n = cpu_name().to_uppercase().replace(' ', "");
    ["7900X3D", "7950X3D", "9900X3D", "9950X3D"].iter().any(|m| n.contains(m))
}

/// Why a tweak should not be used on this PC (None = fine)
/// "Leave all Windows Defender settings untouched" (user setting)
pub static LEAVE_DEFENDER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// network boosts that reconnect the internet wait for the next restart (default)
pub static NET_LATER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// running from the after-restart task: apply network boosts for real
static NET_HEADLESS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const NET_TASK: &str = "Floppa Boost network boosts after restart";

/// boosts that change a network adapter setting: Windows restarts the adapter for that, so the
/// internet drops for a few seconds (games disconnect, calls drop)
pub fn reconnects(t: &Tweak) -> bool {
    matches!(
        t.kind,
        Kind::EeeOff | Kind::IntModOff | Kind::NicBuffersMax | Kind::FlowControlOff | Kind::LsoOff | Kind::PacketCoalescingOff | Kind::RssQueuesMax | Kind::ChecksumOn | Kind::WifiRoamLow | Kind::WifiMimoNoSmps | Kind::WifiFastBand | Kind::RssOn | Kind::RssBaseCpu(_) | Kind::RscOff | Kind::NetPowerSaveOff
    )
}

pub fn is_queued(t: &Tweak, b: &Backup) -> bool {
    b.net_queue.iter().any(|x| x == t.id)
}

/// boosts whose values live in the active power plan: switching the plan loses them
fn per_plan(t: &Tweak) -> bool {
    matches!(t.kind, Kind::PowerSetting { .. } | Kind::PowerMulti(_))
}

/// before a power plan switch: the per-plan boosts that are on now
pub fn plan_carry_before(all: &[Tweak], b: &Backup, finals: &Option<PathBuf>) -> Vec<usize> {
    (0..all.len()).filter(|&j| per_plan(&all[j]) && status(&all[j], b, finals) == Status::On).collect()
}

/// after a power plan switch: put those boosts on again in the new plan. (name, error or "")
pub fn plan_carry_after(all: &[Tweak], ids: &[usize], b: &mut Backup, finals: &Option<PathBuf>) -> Vec<(String, String)> {
    cache_clear();
    let mut out = Vec::new();
    for &j in ids {
        let t = &all[j];
        if status(t, b, finals) == Status::Off {
            match apply(t, b, finals) {
                Ok(()) => {
                    log_change(&format!("ON   {} (kept after the power plan switch)", t.name));
                    out.push((t.name.to_string(), String::new()));
                }
                Err(e) => out.push((t.name.to_string(), e)),
            }
        }
    }
    out
}

/// a scheduled task for this user that starts Floppa Boost once after the next sign-in, with
/// administrator rights and no window, to apply the waiting network boosts; it removes itself
fn schedule_net_task() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?.to_string_lossy().replace('\'', "''");
    ps(&format!(
        "$u = $env:USERDOMAIN + '\\' + $env:USERNAME; $a = New-ScheduledTaskAction -Execute '{exe}' -Argument '--apply-network'; $t = New-ScheduledTaskTrigger -AtLogOn -User $u; $t.Delay = 'PT20S'; $p = New-ScheduledTaskPrincipal -UserId $u -LogonType Interactive -RunLevel Highest; $s = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit (New-TimeSpan -Minutes 10); Register-ScheduledTask -TaskName '{NET_TASK}' -Action $a -Trigger $t -Principal $p -Settings $s -Force | Out-Null"
    ))
    .map(|_| ())
}

fn unschedule_net_task() {
    let _ = ps(&format!("Unregister-ScheduledTask -TaskName '{NET_TASK}' -Confirm:$false -ErrorAction SilentlyContinue"));
}

/// "--apply-network": started by the task after a restart. Applies the waiting network boosts.
pub fn run_network_queue() -> i32 {
    NET_HEADLESS.store(true, std::sync::atomic::Ordering::SeqCst);
    let mut b = Backup::load();
    let ids = std::mem::take(&mut b.net_queue);
    b.save();
    let all = all();
    for id in ids {
        if let Some(t) = all.iter().find(|t| t.id == id) {
            match apply(t, &mut b, &None) {
                Ok(()) => log_change(&format!("ON   {} (after restart)", t.name)),
                Err(e) => log_change(&format!("FAIL {} after restart: {e}", t.name)),
            }
        }
    }
    unschedule_net_task();
    0
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub leave_defender: bool,
    /// Boost tab: true = grouped by category, false (default) = most impactful first
    pub sort_by_category: bool,
    /// automatic restore points: RP_DAILY (default), RP_NEVER, RP_EVERY
    pub restore_mode: u8,
    /// true = no automatic update checks (only "Check for updates")
    pub no_auto_update: bool,
    /// the question "Allow automatic updates?" was answered; until then the app never looks for updates by itself
    pub update_answered: bool,
    /// true = network boosts that reconnect the internet are applied right away
    pub net_now: bool,
    /// Clean up: the user's own ticks (category id -> ticked); missing = the category's default
    pub clean_sel: BTreeMap<String, bool>,
}

/// "Reapply" leaves these out: they remove things (Windows features, pen input, encryption,
/// reserved space); once removed, running them again only starts long jobs for nothing
pub fn reapply_skips(t: &Tweak) -> bool {
    matches!(t.kind, Kind::WinFeaturesOff { .. } | Kind::BitLockerOff | Kind::ReservedStorageOff | Kind::HandwritingOff)
}

/// restore point before the first change of the day (default)
pub const RP_DAILY: u8 = 0;
/// never create one automatically (saves disk space)
pub const RP_NEVER: u8 = 1;
/// before every change, also single switches; Windows' 24 h limit is lifted for that one point
pub const RP_EVERY: u8 = 2;

/// should an automatic restore point be made before changing something now?
pub fn restore_point_due(mode: u8) -> bool {
    match mode {
        RP_NEVER => false,
        RP_EVERY => true,
        _ => !restore_point_today(),
    }
}

impl Settings {
    /// automatic updates only after a clear yes
    pub fn auto_update(&self) -> bool {
        self.update_answered && !self.no_auto_update
    }

    /// ask at the first start, and once in copies from before the question; not if the checks were switched off already
    pub fn ask_update(&self) -> bool {
        !self.update_answered && !self.no_auto_update
    }

    pub fn load() -> Self {
        std::fs::read(data_dir().join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    pub fn save(&self) {
        let _ = std::fs::create_dir_all(data_dir());
        if let Ok(j) = serde_json::to_vec_pretty(self) {
            write_atomic(&data_dir().join("settings.json"), &j);
        }
    }
}

const SHADER_CACHE_HANDLER: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\VolumeCaches\D3D Shader Cache";

/// This PC is set up to receive Windows Insider preview builds
/// read once per app start (drawn for several rows every frame)
pub fn insider_pc() -> bool {
    static C: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *C.get_or_init(|| {
        const K: &str = r"SOFTWARE\Microsoft\WindowsSelfHost\Applicability";
        matches!(reg::read(Root::HKLM, K, "BranchName"), Val::Str(ref b) if !b.trim().is_empty()) || reg::read(Root::HKLM, K, "IsBuildFlightingEnabled") == Val::Dword(1)
    })
}

fn browser_installed(rel: &str) -> bool {
    ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"].iter().filter_map(std::env::var_os).any(|base| std::path::Path::new(&base).join(rel).exists())
}

// ---------------- pen handwriting recognition ----------------

const HW_CBS: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\Packages";
const HW_APPX: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

/// Registry-only check (fast): an installed Handwriting language feature (CBS CurrentState 112)
/// or a Microsoft.Ink.Handwriting package registered for this user.
fn handwriting_installed() -> bool {
    let feature = reg::subkeys(Root::HKLM, HW_CBS).iter().any(|k| {
        k.to_ascii_lowercase().starts_with("microsoft-windows-languagefeatures-handwriting-")
            && reg::read(Root::HKLM, &format!(r"{HW_CBS}\{k}"), "CurrentState") == Val::Dword(112)
    });
    feature || reg::subkeys(Root::HKCU, HW_APPX).iter().any(|k| k.starts_with("Microsoft.Ink.Handwriting"))
}

/// Names of the installed Language.Handwriting capabilities (e.g. Language.Handwriting~~~de-DE~0.0.1.0)
fn handwriting_caps() -> Result<Vec<String>, String> {
    let o = crate::run::ps("Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.Handwriting~~~*' -and $_.State -eq 'Installed' } | ForEach-Object { $_.Name }", 300)?;
    if !o.ok {
        return Err("Windows couldn't list its language features (DISM busy? try again in a minute)".into());
    }
    Ok(o.stdout.lines().map(|l| l.trim().to_string()).filter(|l| l.starts_with("Language.Handwriting~~~")).collect())
}

fn remove_handwriting() -> Result<(), String> {
    // the language feature first (it is what reinstalls the packages), then the packages, Main last
    let script = "$ErrorActionPreference='SilentlyContinue'; \
        Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.Handwriting~~~*' -and $_.State -eq 'Installed' } | ForEach-Object { Remove-WindowsCapability -Online -Name $_.Name | Out-Null }; \
        $p = Get-AppxPackage -Name 'Microsoft.Ink.Handwriting*'; \
        $p | Where-Object { $_.Name -notlike '*.Main.*' } | Remove-AppxPackage; \
        $p | Where-Object { $_.Name -like '*.Main.*' } | Remove-AppxPackage";
    let _ = crate::run::ps(script, 900)?;
    if handwriting_installed() {
        return Err("Windows kept some handwriting parts (try again after a restart)".into());
    }
    Ok(())
}

// ---------------- services: shared by ServiceOff and ServicesOff ----------------

fn svc_disable(name: &str, b: &mut Backup) -> Result<(), String> {
    let mut cur = service_start(name).ok_or("this service doesn't exist on your Windows")?;
    // 6 = our own marker for "automatic (delayed start)", so switching back restores it exactly
    if cur == 2 && reg::read(Root::HKLM, &format!(r"SYSTEM\CurrentControlSet\Services\{name}"), "DelayedAutostart") == Val::Dword(1) {
        cur = 6;
    }
    if !b.services.contains_key(name) {
        b.services.insert(name.to_string(), cur);
        b.save();
    }
    set_service_start(name, "disabled")?;
    let _ = sc(&["stop", name]); // may already be stopped, or have running dependents (then it stops at the next restart)
    Ok(())
}

fn svc_restore(name: &str, b: &mut Backup) -> Result<(), String> {
    // Windows default for most of them: automatic
    let old = b.services.remove(name).unwrap_or(2);
    let mode = match old {
        6 => "delayed-auto",
        2 if name == "WSearch" => "delayed-auto",
        2 => "auto",
        3 => "demand",
        4 => "disabled",
        _ => "demand",
    };
    if let Err(e) = set_service_start(name, mode) {
        b.services.insert(name.to_string(), old);
        return Err(e);
    }
    if old == 2 || old == 6 {
        let _ = sc(&["start", name]);
    }
    Ok(())
}

fn ps_long(cmd: &str) -> Result<String, String> {
    let o = crate::run::ps(cmd, 900)?;
    if o.ok && o.stderr.trim().is_empty() {
        Ok(o.stdout)
    } else {
        Err(o.stderr.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("Windows didn't accept it").to_string())
    }
}

// ---------------- Windows features, BitLocker, reserved storage ----------------
// Asking Windows takes 5 to 20 seconds, so the answer is fetched once in the background and kept
// for a minute. Until it's there, these boosts show "Checking Windows features". When it arrives,
// win_features_generation() changes and the window checks all boosts again.

#[derive(Clone, Default)]
pub struct WinFeat {
    /// enabled optional features (DISM names)
    features: Vec<String>,
    /// installed capabilities (full names)
    caps: Vec<String>,
    /// system drive: (VolumeStatus, EncryptionMethod), None when BitLocker isn't available
    bitlocker: Option<(String, String)>,
    /// reserved storage on? None when this Windows doesn't have it
    reserved: Option<bool>,
}

impl WinFeat {
    /// what is still there: "f:Name" for features, "c:Full~Name" for capabilities
    fn present(&self, features: &[&str], caps: &[&str]) -> Vec<String> {
        let mut out: Vec<String> = features.iter().filter(|f| self.features.iter().any(|x| x.eq_ignore_ascii_case(f))).map(|f| format!("f:{f}")).collect();
        for c in caps {
            out.extend(self.caps.iter().filter(|x| x.to_ascii_lowercase().starts_with(&c.to_ascii_lowercase())).map(|x| format!("c:{x}")));
        }
        out
    }
}

static WINFEAT: std::sync::Mutex<Option<WinFeat>> = std::sync::Mutex::new(None);
static WINFEAT_LOADING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static WINFEAT_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static WINFEAT_AT: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);

pub fn win_features_loading() -> bool {
    WINFEAT_LOADING.load(std::sync::atomic::Ordering::SeqCst)
}

pub fn win_features_generation() -> u64 {
    WINFEAT_GEN.load(std::sync::atomic::Ordering::SeqCst)
}

fn query_win_features() -> Option<WinFeat> {
    let script = "$ErrorActionPreference='SilentlyContinue'; \
        $f = @(Get-WindowsOptionalFeature -Online | Where-Object { $_.State -eq 'Enabled' } | ForEach-Object { $_.FeatureName }); \
        $c = @(Get-WindowsCapability -Online | Where-Object { $_.State -eq 'Installed' } | ForEach-Object { $_.Name }); \
        $v = Get-BitLockerVolume -MountPoint $env:SystemDrive; \
        $r = Get-WindowsReservedStorageState; \
        [pscustomobject]@{ f = $f; c = $c; bs = if ($v) { [string]$v.VolumeStatus } else { '' }; bm = if ($v) { [string]$v.EncryptionMethod } else { '' }; r = if ($r) { [string]$r.ReservedStorageState } else { '' } } | ConvertTo-Json -Compress -Depth 3";
    let o = crate::run::ps(script, 180).ok()?;
    let j: serde_json::Value = serde_json::from_str(o.stdout.trim()).ok()?;
    let list = |k: &str| -> Vec<String> {
        match &j[k] {
            serde_json::Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
            serde_json::Value::String(x) => vec![x.clone()],
            _ => vec![],
        }
    };
    let features = list("f");
    let caps = list("c");
    if features.is_empty() && caps.is_empty() {
        return None; // DISM busy or blocked: ask again later instead of treating everything as removed
    }
    let bs = j["bs"].as_str().unwrap_or("").to_string();
    let bm = j["bm"].as_str().unwrap_or("").to_string();
    let r = j["r"].as_str().unwrap_or("");
    Some(WinFeat {
        features,
        caps,
        bitlocker: if bs.is_empty() { None } else { Some((bs, bm)) },
        reserved: match r { "Enabled" => Some(true), "Disabled" => Some(false), _ => None },
    })
}

/// the cached answer; starts a background query when there is none or it's older than a minute
fn win_features() -> Option<WinFeat> {
    let cached = WINFEAT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    let old = WINFEAT_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_none_or(|t| t.elapsed().as_secs() > 60);
    if (cached.is_none() || old) && !WINFEAT_LOADING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        std::thread::spawn(|| {
            let w = query_win_features();
            *WINFEAT_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(std::time::Instant::now());
            if let Some(w) = w {
                *WINFEAT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(w);
                WINFEAT_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
            WINFEAT_LOADING.store(false, std::sync::atomic::Ordering::SeqCst);
        });
    }
    cached
}

/// waits for a fresh answer (used right before changing something)
fn load_win_features() -> Option<WinFeat> {
    let w = query_win_features()?;
    *WINFEAT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(w.clone());
    *WINFEAT_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(std::time::Instant::now());
    Some(w)
}

/// after a change: ask Windows again in the background
fn reload_win_features() {
    *WINFEAT_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    let _ = win_features();
}

static REASONS: std::sync::Mutex<Option<std::collections::HashMap<&'static str, &'static str>>> = std::sync::Mutex::new(None);

/// Why a boost is "Not available", as found by the last status check. The UI only reads this
/// stored text: some reasons need PowerShell or netsh, which must never run on the UI thread.
pub fn not_available_reason(t: &Tweak) -> Option<&'static str> {
    REASONS.lock().ok().and_then(|m| m.as_ref().and_then(|m| m.get(t.id).copied()))
}

fn remember_reason(id: &'static str, r: Option<&'static str>) {
    if let Ok(mut m) = REASONS.lock() {
        let m = m.get_or_insert_with(Default::default);
        match r {
            Some(r) => {
                m.insert(id, r);
            }
            None => {
                m.remove(id);
            }
        }
    }
}

fn compute_reason(t: &Tweak) -> Option<&'static str> {
    if (t.id == "telemetry_level" || t.id == "diagtrack_off" || t.id == "telemetry_traces_off") && insider_pc() {
        return Some("Skipped: this PC gets Windows Insider preview builds, and Microsoft only delivers those while optional diagnostic data is on. If you switched this on earlier and new Insider builds stopped arriving, switch it back off.");
    }
    if matches!(t.kind, Kind::DefenderExclusion | Kind::DefenderLight | Kind::DefenderProcess) && LEAVE_DEFENDER.load(std::sync::atomic::Ordering::SeqCst) {
        return Some("Skipped: you chose to leave all Windows Defender settings untouched (Boost tab).");
    }
    if matches!(t.kind, Kind::DefenderExclusion | Kind::DefenderLight | Kind::DefenderProcess) && DEFENDER_OFF.load(std::sync::atomic::Ordering::SeqCst) {
        return Some("Not available: Windows Defender isn't running on this PC (another antivirus is in charge). Add THE FINALS to that antivirus' exclusions instead.");
    }
    if matches!(t.kind, Kind::SteamOverlayFinals) && crate::steam::finals_configs().is_empty() {
        return Some("Not available: no Steam account on this PC has THE FINALS (only the Steam version has this setting).");
    }
    if t.id == "power_mode_best" && active_plan().is_some_and(|p| p != BALANCED_PLAN) {
        return Some("Not needed: Windows only has the power mode slider on the Balanced plan. Your power plan (e.g. Ultimate Performance) already decides the CPU speed, and the CPU boost tweaks above cover the rest.");
    }
    if matches!(t.kind, Kind::MmAgentOff(_)) && service_start("SysMain") == Some(4) {
        return Some("Not needed while SysMain is off: Windows' memory manager agent runs inside SysMain, so memory compression and page combining stop with it, and this setting can't be changed. Switch \"SysMain off\" back off to use this instead.");
    }
    if t.id == "chrome_background_off" && !browser_installed(r"Google\Chrome\Application\chrome.exe") {
        return Some("Not needed: Google Chrome isn't installed.");
    }
    if t.id == "brave_background_off" && !browser_installed(r"BraveSoftware\Brave-Browser\Application\brave.exe") {
        return Some("Not needed: Brave isn't installed.");
    }
    if t.id == "fast_startup_off" && hibernate_on() == Some(false) {
        return Some("Not needed: hibernation is off, and Fast Startup can't run without it.");
    }
    if t.id == "slideshow_paused" && desktop_state().is_some_and(|(_, _, kind)| kind.is_some() && kind != Some(2)) {
        return Some("Not needed: your desktop background isn't a slideshow.");
    }
    if let Kind::ServicesOff { names, .. } = t.kind {
        if names.iter().all(|n| service_start(n).is_none()) {
            return Some("Not needed: none of these services are part of your Windows version.");
        }
    }
    if matches!(t.kind, Kind::WinFeaturesOff { .. } | Kind::BitLockerOff | Kind::ReservedStorageOff) {
        match win_features() {
            None => return Some("Checking Windows features..."),
            Some(w) => match t.kind {
                Kind::BitLockerOff => match &w.bitlocker {
                    None => return Some("Not needed: BitLocker isn't available on this Windows."),
                    Some((_, m)) if m.to_ascii_lowercase().contains("hardware") => return Some("Not needed: your SSD encrypts by itself (hardware encryption), which costs no speed."),
                    _ => {}
                },
                Kind::ReservedStorageOff if w.reserved.is_none() => return Some("Not needed: this Windows has no reserved storage."),
                Kind::WinFeaturesOff { features, caps } if w.present(features, caps).is_empty() => return Some("Not needed: this isn't installed on your Windows."),
                _ => {}
            },
        }
    }
    if matches!(t.kind, Kind::MmAgentOff("MemoryCompression")) && service_start("SysMain") == Some(4) {
        return Some("Not needed: SysMain is off, and Windows doesn't compress memory without it.");
    }
    if let Kind::ServiceOff(name) = t.kind {
        if service_start(name).is_none() {
            return Some("Not needed: this service isn't part of your Windows version.");
        }
    }
    match t.kind {
        Kind::RssBaseCpu(_) if rss_base_states().is_empty() => {
            return Some(if rss_states().iter().any(|(n, on)| n != "*global*" && !*on) {
                "Switch on \"Receive Side Scaling on\" first: this boost moves its work off core 0."
            } else {
                "Not available: your connected network adapter's driver doesn't offer Receive Side Scaling."
            });
        }
        Kind::RscOff if rsc_states().is_empty() => return Some("Not needed: your connected network adapter doesn't bundle TCP packets (no RSC support)."),
        Kind::UroOff if uro_state().is_none() => return Some("Not available: Windows didn't report this setting. UDP packet bundling exists since Windows 11 24H2."),
        Kind::FlowControlOff if flowctl_props().is_empty() => return Some("Not available: no connected wired adapter whose driver offers a flow control setting."),
        Kind::LsoOff if lso_props().is_empty() => return Some("Not available: your connected network adapter's driver has no large send offload setting."),
        Kind::PacketCoalescingOff if coalescing_props().is_empty() => return Some("Not available: your connected network adapter's driver has no packet coalescing setting."),
        Kind::RssQueuesMax if rss_queue_props().is_empty() => return Some("Not available: your connected network adapter's driver has no setting for the number of receive queues."),
        _ => {}
    }
    if t.id == "prefer_ipv4" {
        if let Val::Dword(v) = reg::read(Root::HKLM, TCPIP6_PARAMS, "DisabledComponents") {
            if v != 0 && v != 0x20 {
                return Some("Left alone: your IPv6 settings were already changed by something else (DisabledComponents), and Floppa Boost doesn't overwrite them.");
            }
        }
    }
    if dual_ccd_x3d() && (t.id == "power_plan" || t.id == "core_parking_off") {
        return Some("Skipped on your AMD X3D CPU: it needs the Balanced plan and core parking to keep THE FINALS on the 3D V-Cache cores. Use \"Windows power mode: Best performance\" instead.");
    }
    None
}

// ---------------- network adapters ----------------

pub struct EeeProp {
    adapter: String,
    keyword: String,
    value: String,
    off: String,
}

// ---------------- network adapters: one shared snapshot ----------------

/// One advanced driver property of a physical adapter, as Get-NetAdapterAdvancedProperty reports it.
#[derive(Default, Clone, Debug)]
pub struct AdvRow {
    adapter: String,
    up: bool,
    wired: bool,
    wifi: bool,
    keyword: String,
    display: String,
    value: Vec<String>,
    valid: Vec<String>,
    valid_disp: Vec<String>,
    max: String,
}

/// Per connected adapter: RSS on / base CPU, TCP RSC on, "allow the computer to turn off this device".
#[derive(Default, Clone, Debug)]
pub struct NicRow {
    adapter: String,
    rss: Option<bool>,
    rss_base: Option<u32>,
    rsc: Option<bool>,
    pm: Option<String>,
}

#[derive(Default, Clone, Debug)]
pub struct NetSnap {
    props: Vec<AdvRow>,
    nics: Vec<NicRow>,
    rss_global: Option<bool>,
}

/// Everything the network boosts need, in ONE PowerShell run (before 0.74 every network boost started
/// its own). Fields are separated by char 31 and list items by char 30, so adapter names and German
/// driver texts pass through unchanged and no JSON quirks of Windows PowerShell 5.1 apply.
const NET_SNAP_SCRIPT: &str = "$ErrorActionPreference='SilentlyContinue'; $WarningPreference='SilentlyContinue'; [Console]::OutputEncoding=[Text.Encoding]::UTF8; $u=[string][char]31; $r=[string][char]30; function J($x) { (@($x) | ForEach-Object { [string]$_ }) -join $r }; $g=Get-NetOffloadGlobalSetting; if ($g) { 'G'+$u+[int]($g.ReceiveSideScaling -eq 'Enabled') }; foreach ($n in @(Get-NetAdapter -Physical)) { $a=$n.Name; $up=[int]($n.Status -eq 'Up'); $w=[int]($n.MediaType -eq '802.3'); $f=[int]($n.NdisPhysicalMedium -eq 9); foreach ($p in @(Get-NetAdapterAdvancedProperty -Name $a -AllProperties)) { 'P'+$u+$a+$u+$up+$u+$w+$u+$f+$u+$p.RegistryKeyword+$u+$p.DisplayName+$u+(J $p.RegistryValue)+$u+(J $p.ValidRegistryValues)+$u+(J $p.ValidDisplayValues)+$u+[string]$p.NumericParameterMaxValue }; if ($up) { $s=Get-NetAdapterRss -Name $a; $c=Get-NetAdapterRsc -Name $a; $m=Get-NetAdapterPowerManagement -Name $a; 'N'+$u+$a+$u+$(if ($s) { [int][bool]$s.Enabled } else { '-' })+$u+$(if ($s) { [string]$s.BaseProcessorNumber } else { '-' })+$u+$(if ($c) { [int]([bool]$c.IPv4Enabled -or [bool]$c.IPv6Enabled) } else { '-' })+$u+$(if ($m) { [string]$m.AllowComputerToTurnOffDevice } else { '-' }) } }";

fn parse_net_snap(out: &str) -> NetSnap {
    fn list(s: &str) -> Vec<String> {
        if s.is_empty() { vec![] } else { s.split('\u{1e}').map(|x| x.to_string()).collect() }
    }
    fn flag(s: &str) -> Option<bool> {
        match s.trim() {
            "1" => Some(true),
            "0" => Some(false),
            _ => None,
        }
    }
    let mut snap = NetSnap::default();
    for line in out.lines() {
        let f: Vec<&str> = line.trim_end_matches('\r').split('\u{1f}').collect();
        match f.first().map(|s| s.trim_start_matches('\u{feff}').trim()) {
            Some("G") if f.len() >= 2 => snap.rss_global = flag(f[1]),
            Some("P") if f.len() >= 11 => snap.props.push(AdvRow {
                adapter: f[1].to_string(),
                up: f[2] == "1",
                wired: f[3] == "1",
                wifi: f[4] == "1",
                keyword: f[5].to_string(),
                display: f[6].to_string(),
                value: list(f[7]),
                valid: list(f[8]),
                valid_disp: list(f[9]),
                max: f[10].trim().to_string(),
            }),
            Some("N") if f.len() >= 6 => snap.nics.push(NicRow {
                adapter: f[1].to_string(),
                rss: flag(f[2]),
                rss_base: f[3].trim().parse().ok(),
                rsc: flag(f[4]),
                pm: if f[5].trim() == "-" || f[5].trim().is_empty() { None } else { Some(f[5].trim().to_string()) },
            }),
            _ => {}
        }
    }
    snap
}

static NET_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static NET_SNAP: std::sync::Mutex<Option<(std::time::Instant, u64, std::sync::Arc<NetSnap>)>> = std::sync::Mutex::new(None);

/// The shared snapshot, read at most once per refresh: the status checks run on several threads at
/// once, and all of them wait for the one PowerShell run instead of starting their own. Any change
/// by Floppa Boost (cache_clear) makes the next call read again.
fn net_snap() -> std::sync::Arc<NetSnap> {
    let mut g = NET_SNAP.lock().unwrap_or_else(|e| e.into_inner());
    let gen = NET_GEN.load(std::sync::atomic::Ordering::SeqCst);
    if let Some((t, sg, s)) = g.as_ref() {
        if *sg == gen && t.elapsed() < std::time::Duration::from_secs(15) {
            return s.clone();
        }
    }
    match crate::run::ps(NET_SNAP_SCRIPT, 60) {
        Ok(o) => {
            let s = std::sync::Arc::new(parse_net_snap(&o.stdout));
            *g = Some((std::time::Instant::now(), gen, s.clone()));
            s
        }
        // not cached: the next check tries again
        Err(_) => std::sync::Arc::new(NetSnap::default()),
    }
}

fn adv(r: &AdvRow, off: String) -> EeeProp {
    EeeProp { adapter: r.adapter.clone(), keyword: r.keyword.clone(), value: r.value.join(","), off }
}

/// "Disabled"/"Off" in the driver's display values (English and German drivers)
fn is_off_word(d: &str) -> bool {
    matches!(d.trim().to_lowercase().as_str(), "disable" | "disabled" | "off" | "aus" | "deaktiviert")
}

/// last valid registry value whose display text matches (same rule as the old PowerShell loops)
fn reg_for_display(r: &AdvRow, m: impl Fn(&str) -> bool) -> Option<String> {
    let mut found = None;
    for (i, d) in r.valid_disp.iter().enumerate() {
        if m(d) {
            if let Some(v) = r.valid.get(i) {
                found = Some(v.clone());
            }
        }
    }
    found
}

fn max_valid(r: &AdvRow) -> Option<i64> {
    r.valid.iter().filter_map(|v| v.trim().parse::<i64>().ok()).max()
}

fn eee_select(s: &NetSnap) -> Vec<EeeProp> {
    fn energy_efficient(d: &str) -> bool {
        // "Energy.?Efficient": nothing or one character between the words
        d.find("energy").is_some_and(|i| {
            let rest = &d[i + 6..];
            rest.starts_with("efficient") || rest.chars().next().is_some_and(|c| rest[c.len_utf8()..].starts_with("efficient"))
        })
    }
    s.props
        .iter()
        .filter(|r| r.wired)
        .filter(|r| {
            let k = r.keyword.to_lowercase();
            let d = r.display.to_lowercase();
            matches!(k.as_str(), "eee" | "*eee" | "enableeee" | "*enableeee" | "powersavingmode" | "gigalite" | "sipsenabled" | "autopowersavemodeenabled")
                || k.contains("advancedeee")
                || k.contains("greenethernet")
                || energy_efficient(&d)
                || ["green ethernet", "power saving mode", "gigabit lite", "system idle power saver"].iter().any(|w| d.contains(w))
        })
        .filter_map(|r| reg_for_display(r, is_off_word).map(|off| adv(r, off)))
        .collect()
}

fn intmod_select(s: &NetSnap) -> Vec<EeeProp> {
    s.props.iter().filter(|r| r.up && r.keyword.eq_ignore_ascii_case("*InterruptModeration") && r.valid.iter().any(|v| v == "0")).map(|r| adv(r, "0".into())).collect()
}

fn buffers_select(s: &NetSnap) -> Vec<EeeProp> {
    s.props
        .iter()
        .filter(|r| r.up && (r.keyword.eq_ignore_ascii_case("*ReceiveBuffers") || r.keyword.eq_ignore_ascii_case("*TransmitBuffers")))
        .filter_map(|r| r.max.parse::<i64>().ok().or_else(|| max_valid(r)).map(|t| adv(r, t.to_string())))
        .collect()
}

fn checksum_select(s: &NetSnap) -> Vec<EeeProp> {
    fn is_checksum(k: &str) -> bool {
        let k = k.to_lowercase();
        let Some(rest) = k.strip_prefix('*') else { return false };
        ["tcpudp", "tcp", "udp", "ip"].iter().any(|p| rest.strip_prefix(p).is_some_and(|r| r == "checksumoffloadipv4" || r == "checksumoffloadipv6"))
    }
    s.props
        .iter()
        .filter(|r| r.up && is_checksum(&r.keyword))
        .filter_map(|r| {
            let nums: Vec<i64> = r.valid.iter().filter_map(|v| v.trim().parse().ok()).collect();
            let t = if nums.contains(&3) { Some(3) } else { nums.iter().copied().max() };
            t.map(|t| adv(r, t.to_string()))
        })
        .collect()
}

fn roam_select(s: &NetSnap) -> Vec<EeeProp> {
    fn lowest(d: &str) -> bool {
        let d = d.trim().to_lowercase();
        let d = d.strip_prefix("1.").map(|x| x.trim_start()).unwrap_or(&d).to_string();
        matches!(d.as_str(), "lowest" | "niedrigst" | "niedrigste")
    }
    s.props
        .iter()
        .filter(|r| r.wifi && (r.keyword.to_lowercase().contains("roam") || r.display.to_lowercase().contains("roam")))
        .filter_map(|r| reg_for_display(r, lowest).or_else(|| reg_for_display(r, is_off_word)).map(|off| adv(r, off)))
        .collect()
}

/// Wi-Fi "MIMO power save mode" set to "No SMPS" (Intel wording; matched on the value's text)
fn mimo_select(s: &NetSnap) -> Vec<EeeProp> {
    s.props
        .iter()
        .filter(|r| r.wifi && r.up)
        .filter(|r| {
            let k = r.keyword.to_lowercase();
            let d = r.display.to_lowercase();
            k.contains("mimopowersave") || d.contains("mimo power save") || d.contains("mimo-energiespar") || d.contains("smps")
        })
        .filter_map(|r| reg_for_display(r, |v| v.to_lowercase().replace(' ', "").contains("nosmps") || v.to_lowercase().contains("kein smps")).map(|on| adv(r, on)))
        .collect()
}

/// Wi-Fi "Preferred band": 6 GHz if the driver offers it, else 5 GHz (matched on the value's text)
fn band_select(s: &NetSnap) -> Vec<EeeProp> {
    fn ghz(v: &str, n: &str) -> bool {
        let v = v.to_lowercase().replace(' ', "").replace(',', ".");
        v.contains(&format!("{n}ghz")) && !v.contains(&format!("2.{n}ghz")) && !v.starts_with("no") && !v.contains("keine")
    }
    s.props
        .iter()
        .filter(|r| r.wifi && r.up)
        .filter(|r| {
            let k = r.keyword.to_lowercase();
            let d = r.display.to_lowercase();
            k.contains("preferredband") || d.contains("preferred band") || d.contains("bevorzugtes band") || d.contains("bevorzugter band")
        })
        .filter_map(|r| reg_for_display(r, |v| ghz(v, "6")).or_else(|| reg_for_display(r, |v| ghz(v, "5"))).map(|on| adv(r, on)))
        .collect()
}

/// standardized keyword set to "0" where the driver offers 0 (connected adapters; `wired_only` for wired ones)
fn zero_select(s: &NetSnap, keywords: &[&str], wired_only: bool) -> Vec<EeeProp> {
    s.props
        .iter()
        .filter(|r| r.up && (!wired_only || r.wired) && keywords.iter().any(|k| r.keyword.eq_ignore_ascii_case(k)) && r.valid.iter().any(|v| v == "0"))
        .map(|r| adv(r, "0".into()))
        .collect()
}

fn rss_queue_select(s: &NetSnap) -> Vec<EeeProp> {
    s.props.iter().filter(|r| r.up && r.keyword.eq_ignore_ascii_case("*NumRssQueues")).filter_map(|r| max_valid(r).map(|t| adv(r, t.to_string()))).collect()
}

/// physical adapters that are connected: (name, "allow turn off" enabled); "Unsupported" ones skipped
fn net_powersave() -> Vec<(String, bool)> {
    net_snap().nics.iter().filter_map(|n| n.pm.as_ref().filter(|v| !v.eq_ignore_ascii_case("Unsupported")).map(|v| (n.adapter.clone(), v.eq_ignore_ascii_case("Enabled")))).collect()
}

fn eee_props() -> Vec<EeeProp> {
    eee_select(&net_snap())
}

fn intmod_props() -> Vec<EeeProp> {
    intmod_select(&net_snap())
}

fn nic_buffer_props() -> Vec<EeeProp> {
    buffers_select(&net_snap())
}

fn checksum_props() -> Vec<EeeProp> {
    checksum_select(&net_snap())
}

fn roam_props() -> Vec<EeeProp> {
    roam_select(&net_snap())
}

fn mimo_props() -> Vec<EeeProp> {
    mimo_select(&net_snap())
}

fn band_props() -> Vec<EeeProp> {
    band_select(&net_snap())
}

fn flowctl_props() -> Vec<EeeProp> {
    zero_select(&net_snap(), &["*FlowControl"], true)
}

fn lso_props() -> Vec<EeeProp> {
    zero_select(&net_snap(), &["*LsoV1IPv4", "*LsoV2IPv4", "*LsoV2IPv6"], false)
}

fn coalescing_props() -> Vec<EeeProp> {
    zero_select(&net_snap(), &["*PacketCoalescing"], false)
}

fn rss_queue_props() -> Vec<EeeProp> {
    rss_queue_select(&net_snap())
}

/// RSS per connected adapter, plus "*global*" for Windows' own switch
fn rss_states() -> Vec<(String, bool)> {
    let s = net_snap();
    s.rss_global.map(|g| ("*global*".to_string(), g)).into_iter().chain(s.nics.iter().filter_map(|n| n.rss.map(|on| (n.adapter.clone(), on)))).collect()
}

/// RSS base processor per connected, RSS-enabled adapter
fn rss_base_states() -> Vec<(String, u32)> {
    net_snap().nics.iter().filter(|n| n.rss == Some(true)).filter_map(|n| n.rss_base.map(|b| (n.adapter.clone(), b))).collect()
}

/// TCP RSC per connected adapter: on = IPv4 or IPv6 coalescing enabled
fn rsc_states() -> Vec<(String, bool)> {
    net_snap().nics.iter().filter_map(|n| n.rsc.map(|on| (n.adapter.clone(), on))).collect()
}

const QOS_KEY: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip\QoS";

/// all three THE FINALS QoS policies exist and "Do not use NLA" is set
fn qos_finals_on() -> bool {
    let nla = matches!(reg::read(Root::HKLM, QOS_KEY, "Do not use NLA"), Val::Str(ref v) if v.trim() == "1") || matches!(reg::read(Root::HKLM, QOS_KEY, "Do not use NLA"), Val::Dword(1));
    if !nla {
        return false;
    }
    let out = psq("@(Get-NetQosPolicy -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'Floppa Boost THE FINALS*' -and $_.DSCPAction -eq 46 }).Count").unwrap_or_default();
    out.trim().parse::<u32>().unwrap_or(0) >= 3
}

/// Every device with a "turn off this device to save power" switch, except physical network adapters
/// (those belong to the network boost). WMI class MSPower_DeviceEnable in root\wmi.
const DEVICE_POWER_QUERY: &str = "$nets = @(Get-NetAdapter -Physical -ErrorAction SilentlyContinue | ForEach-Object { $_.PnPDeviceID } | Where-Object { $_ }); Get-CimInstance -Namespace root\\wmi -ClassName MSPower_DeviceEnable -ErrorAction Stop | Where-Object { $n = $_.InstanceName; -not ($nets | Where-Object { $n.StartsWith($_, [StringComparison]::OrdinalIgnoreCase) }) }";

/// (WMI instance name, power saving allowed)
fn device_power_states() -> Vec<(String, bool)> {
    psq(&format!("{DEVICE_POWER_QUERY} | ForEach-Object {{ $_.InstanceName + '|' + $_.Enable }}"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (n, v) = l.trim().rsplit_once('|')?;
            Some((n.to_string(), v.trim().eq_ignore_ascii_case("true")))
        })
        .collect()
}

// ---------------- TRIM ----------------

/// disablelastaccess 0-3 (registry value is 0x8000000X when system managed)
fn last_access() -> Option<u32> {
    match reg::read(Root::HKLM, r"SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisableLastAccessUpdate") {
        Val::Dword(v) => Some(v & 3),
        _ => Some(2),
    }
}

/// TCP auto-tuning level of the Internet profile, lowercase (normal = Windows default)
fn tcp_autotune() -> Option<String> {
    let o = psq("(Get-NetTCPSetting -SettingName Internet -ErrorAction Stop).AutoTuningLevelLocal").ok()?;
    let v = o.trim().to_lowercase();
    ["disabled", "highlyrestricted", "restricted", "normal", "experimental"].contains(&v.as_str()).then_some(v)
}

/// Get-MMAgent: Some(true) = feature on
fn mmagent(name: &str) -> Option<bool> {
    let o = psq("Get-MMAgent | ForEach-Object { [string]$_.MemoryCompression + '|' + [string]$_.PageCombining }").ok()?;
    let (mc, pc) = o.trim().split_once('|')?;
    let v = if name == "MemoryCompression" { mc } else { pc };
    match v.trim().to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// `netsh int udp show global`: first row is the receive offload (URO) state. Some(true) = on.
/// None on Windows versions without URO. netsh may print the values in the Windows language.
fn uro_state() -> Option<bool> {
    let o = cached("netsh-udp-global", || crate::run::run("netsh", &["int", "udp", "show", "global"], 15).map(|o| o.stdout)).ok()?;
    parse_uro(&o)
}

fn parse_uro(out: &str) -> Option<bool> {
    let line = out.lines().find(|l| l.contains(':'))?;
    let v = line.rsplit(':').next()?.trim().to_lowercase();
    match v.as_str() {
        "enabled" | "aktiviert" | "default" | "standard" => Some(true),
        "disabled" | "deaktiviert" => Some(false),
        _ => None,
    }
}

fn netsh_uro(state: &str) -> Result<(), String> {
    let o = crate::run::run("netsh", &["int", "udp", "set", "global", &format!("uro={state}")], 15)?;
    cache_clear();
    if o.ok { Ok(()) } else { Err("netsh refused the UDP receive coalescing setting".into()) }
}

fn netsh_autotune(level: &str) -> Result<(), String> {
    let o = crate::run::run("netsh", &["int", "tcp", "set", "global", &format!("autotuninglevel={level}")], 15)?;
    if o.ok { Ok(()) } else { Err("netsh refused the auto-tuning level".into()) }
}

fn fsutil_set(what: &str, v: u32) -> Result<(), String> {
    let o = crate::run::run("fsutil", &["behavior", "set", what, &v.to_string()], 15)?;
    if o.ok { Ok(()) } else { Err(format!("fsutil refused {what}")) }
}

fn trim_disabled() -> Option<u32> {
    let o = crate::run::run("fsutil", &["behavior", "query", "DisableDeleteNotify"], 10).ok()?;
    let line = o.stdout.lines().find(|l| l.contains("NTFS"))?.to_string();
    let after = line.split('=').nth(1)?;
    after.trim().chars().next()?.to_digit(10)
}

fn fsutil_trim(v: u32) -> Result<(), String> {
    let o = crate::run::run("fsutil", &["behavior", "set", "DisableDeleteNotify", &v.to_string()], 15)?;
    if o.ok { Ok(()) } else { Err("fsutil refused the TRIM change".into()) }
}

// ---------------- services and scheduled tasks ----------------

/// (EnableLowCpuPriority, ScanAvgCPULoadFactor) or None if Defender isn't running
fn defender_scan() -> Option<(bool, u32)> {
    let out = psq("$p = Get-MpPreference -ErrorAction Stop; [string]$p.EnableLowCpuPriority + '|' + [string]$p.ScanAvgCPULoadFactor").ok()?;
    let line = out.lines().find(|l| l.contains('|'))?;
    let (a, b) = line.trim().split_once('|')?;
    Some((a.eq_ignore_ascii_case("true"), b.trim().parse().ok()?))
}

/// foreground boost present (low 2 bits != 0) = "Programs"; 0x18 style values = "Background services"
/// background update bandwidth already capped (0 / missing = Windows adjusts dynamically, no cap)
fn update_bw_ok() -> bool {
    matches!(reg::read(Root::HKLM, r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DOPercentageMaxBackgroundBandwidth"), Val::Dword(v) if (1..=50).contains(&v))
}

/// SystemResponsiveness: Windows treats 0 as 10, values are rounded up to multiples of 10
fn responsiveness_ok() -> bool {
    matches!(reg::read(Root::HKLM, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile", "SystemResponsiveness"), Val::Dword(v) if v <= 10)
}

fn scheduling_programs() -> bool {
    match reg::read(Root::HKLM, r"SYSTEM\CurrentControlSet\Control\PriorityControl", "Win32PrioritySeparation") {
        Val::Dword(v) => v & 0x3 != 0,
        _ => true, // missing = Windows default (Programs)
    }
}

fn service_start(name: &str) -> Option<u32> {
    match reg::read(Root::HKLM, &format!(r"SYSTEM\CurrentControlSet\Services\{name}"), "Start") {
        Val::Dword(v) => Some(v),
        _ => None,
    }
}

/// Sets a service's start type. `sc config` refuses per-user service templates
/// (OneSyncSvc, CDPUserSvc ...); for those Microsoft's documented route is the Start value in the registry.
fn set_service_start(name: &str, mode: &str) -> Result<(), String> {
    match sc(&["config", name, "start=", mode]) {
        Ok(()) => Ok(()),
        Err(e) => {
            let key = format!(r"SYSTEM\CurrentControlSet\Services\{name}");
            if !reg::key_exists(Root::HKLM, &key) {
                return Err(e);
            }
            let (start, delayed) = match mode {
                "disabled" => (4, None),
                "demand" => (3, None),
                "delayed-auto" => (2, Some(1)),
                _ => (2, Some(0)),
            };
            reg::write(Root::HKLM, &key, "Start", &Val::Dword(start)).map_err(|_| e.clone())?;
            if let Some(dv) = delayed {
                let _ = reg::write(Root::HKLM, &key, "DelayedAutostart", &Val::Dword(dv));
            }
            Ok(())
        }
    }
}

fn sc(args: &[&str]) -> Result<(), String> {
    let o = crate::run::run("sc.exe", args, 20)?;
    if o.ok { Ok(()) } else { Err(format!("sc {} failed", args.join(" "))) }
}

/// tasks of "Background diagnostic tasks off" (the shared task backup list also holds the telemetry tasks)
fn is_office_task(key: &str) -> bool {
    key.contains("OfficeTelemetryAgent")
}

fn is_extra_task(key: &str) -> bool {
    ["StartupAppTask", "\\Autochk\\", "SpeechModelDownloadTask"].iter().any(|p| key.contains(p))
}

fn is_maint_task(key: &str) -> bool {
    ["MemoryDiagnostic", "WinSAT"].iter().any(|p| key.contains(p))
}

fn is_diag_task(key: &str) -> bool {
    ["Power Efficiency Diagnostics", "DiskDiagnostic", "MareBackup", "\\Maps\\"].iter().any(|p| key.contains(p))
}

/// Restores every backed-up entry. Entries that fail stay in the backup (so nothing is forgotten
/// and it can be tried again); entries for which `gone` is true are dropped without trying.
fn restore_list<T>(list: &mut Vec<T>, gone: impl Fn(&T) -> bool, mut op: impl FnMut(&T) -> Result<(), String>) -> Result<(), String> {
    let mut failed = Vec::new();
    let mut first_err = None;
    for x in std::mem::take(list) {
        if gone(&x) {
            continue;
        }
        if let Err(e) = op(&x) {
            first_err.get_or_insert(e);
            failed.push(x);
        }
    }
    *list = failed;
    match first_err {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

/// Names of all network adapters Windows knows right now (None = could not ask)
fn adapter_names() -> Option<Vec<String>> {
    let out = psq("(Get-NetAdapter -IncludeHidden -ErrorAction Stop).Name -join \"`n\"").ok()?;
    let v: Vec<String> = out.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    (!v.is_empty()).then_some(v)
}

/// true when the adapter was removed or renamed since the backup was made
fn adapter_gone(name: &str) -> bool {
    adapter_names().is_some_and(|v| !v.iter().any(|n| n.eq_ignore_ascii_case(name)))
}

fn set_adv(a: &str, k: &str, v: &str) -> Result<(), String> {
    ps(&format!("Set-NetAdapterAdvancedProperty -Name '{}' -RegistryKeyword '{}' -RegistryValue '{}'", a.replace('\'', "''"), k.replace('\'', "''"), v.replace('\'', "''"))).map(|_| ())
}

/// existing tasks only: ("path|name", enabled). State is read as a number, so any Windows language works.
fn task_states(list: &[(&str, &str)]) -> Vec<(String, bool)> {
    let mut script = String::new();
    for (path, name) in list {
        script.push_str(&format!(
            "$t = Get-ScheduledTask -TaskPath '{}' -TaskName '{}' -ErrorAction SilentlyContinue; if ($t) {{ '{}|{}|' + [int]$t.State }}\n",
            path.replace('\'', "''"),
            name.replace('\'', "''"),
            path,
            name
        ));
    }
    psq(&script)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            let (key, state) = l.rsplit_once('|')?;
            // 1 = Disabled, 2 = Queued, 3 = Ready, 4 = Running
            Some((key.to_string(), state.trim() != "1"))
        })
        .collect()
}

fn hibernate_on() -> Option<bool> {
    match reg::read(Root::HKLM, r"SYSTEM\CurrentControlSet\Control\Power", "HibernateEnabled") {
        Val::Dword(v) => Some(v != 0),
        _ => None,
    }
}

fn active_plan() -> Option<String> {
    if let Some(g) = active_plan_api() {
        return Some(guid_str(&g));
    }
    powercfg(&["/getactivescheme"]).ok().and_then(|t| find_guid(&t))
}

fn plan_exists(guid: &str) -> bool {
    powercfg(&["/list"]).map(|t| t.to_lowercase().contains(guid)).unwrap_or(false)
}

// ---------------- state / apply / revert ----------------

fn effective(r: &RegSet) -> Val {
    match reg::read(r.root, r.path, r.name) {
        Val::Missing => r.when_missing.clone(),
        v => v,
    }
}

fn delivery_ok() -> bool {
    // 0 = off, 1 = local network only (Windows default), 99/100 = bypass/simple: none upload over the internet.
    // Only 2 (group) and 3 (internet) upload to other PCs over the internet.
    !matches!(
        reg::read(Root::HKU, r"S-1-5-20\Software\Microsoft\Windows\CurrentVersion\DeliveryOptimization\Settings", "DownloadMode"),
        Val::Dword(2) | Val::Dword(3)
    )
}

/// Minimum processor state (plugged in) of the active plan, in %. Language independent.
fn min_cpu_state_ac() -> Option<u32> {
    let out = powercfg(&["/qh", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMIN"]).ok()?;
    let hex: Vec<u32> = out
        .split_whitespace()
        .filter_map(|w| w.strip_prefix("0x").and_then(|h| u32::from_str_radix(h, 16).ok()))
        .collect();
    // order: min possible, max possible, increment, AC index, DC index
    if hex.len() >= 2 { Some(hex[hex.len() - 2]) } else { None }
}

pub fn is_on(t: &Tweak, b: &Backup, finals: &Option<PathBuf>) -> bool {
    if let Some(items) = item_states(t) {
        if items.is_empty() && matches!(t.kind, Kind::DevicePowerOff | Kind::TasksOff(_)) {
            return false;
        }
        return items.iter().filter(|(k, done)| !b.is_refused(t.id, k) && !came_back(t, b, k, *done)).all(|(_, done)| *done);
    }
    if let Some(f) = t.detect {
        return f();
    }
    match &t.kind {
        Kind::Reg(sets) => sets.iter().all(|r| effective(r) == r.on),
        Kind::DxGlobal { key, on, .. } => dx_get().iter().any(|(k, v)| k == key && v == on),
        Kind::GpuPrefFinals => match finals {
            Some(f) => {
                let exes = finals_exes_in(f);
                !exes.is_empty() && exes.iter().all(|p| matches!(reg::read(Root::HKCU, DX_KEY, p), Val::Str(s) if dx_parse(&s).iter().any(|(k, v)| k.eq_ignore_ascii_case("GpuPreference") && v == "2")))
            }
            None => false,
        },
        Kind::PowerSetting { sub, settings, on, .. } => {
            // settings that don't exist on this CPU (e.g. E-core preference without E-cores) are ignored
            let vals: Vec<u32> = settings.iter().filter_map(|st| power_setting_ac(sub, st)).collect();
            !vals.is_empty() && vals.iter().all(|v| v == on)
        }
        Kind::PowerMulti(list) => {
            let vals: Vec<bool> = list.iter().filter_map(|(sub, st, on)| multi_target(sub, st, *on).and_then(|want| power_setting_ac(sub, st).map(|v| v == want))).collect();
            !vals.is_empty() && vals.iter().all(|ok| *ok)
        }
        Kind::PowerModeBest => power_mode().is_some_and(|g| guid_str(&g) == guid_str(&BEST_PERF)),
        Kind::AccessKeys => access_flags().is_some_and(|f| f.iter().all(|x| x & HOTKEYACTIVE == 0)),
        Kind::HibernateOff => hibernate_on() == Some(false),
        Kind::DefenderExclusion => match finals {
            Some(f) => {
                let have = defender_exclusions();
                defender_targets(f).iter().all(|t| have.iter().any(|h| h.trim_end_matches('\\').eq_ignore_ascii_case(t.trim_end_matches('\\'))))
            }
            None => false,
        },
        Kind::AnimationsOff => animations() == Some((false, false)),
        Kind::NetPowerSaveOff => net_powersave().iter().all(|(_, on)| !on),
        Kind::EeeOff => eee_props().iter().all(|p| p.value == p.off),
        Kind::WifiRoamLow => roam_props().iter().all(|p| p.value == p.off),
        Kind::WifiMimoNoSmps => mimo_props().iter().all(|p| p.value == p.off),
        Kind::WifiFastBand => band_props().iter().all(|p| p.value == p.off),
        Kind::ChecksumOn => checksum_props().iter().all(|p| p.value == p.off),
        Kind::IntModOff => intmod_props().iter().all(|p| p.value == p.off),
        Kind::NicBuffersMax => nic_buffer_props().iter().all(|p| p.value == p.off),
        Kind::MmAgentOff(n) => mmagent(n) == Some(false),
        Kind::FlowControlOff => flowctl_props().iter().all(|p| p.value == p.off),
        Kind::LsoOff => lso_props().iter().all(|p| p.value == p.off),
        Kind::PacketCoalescingOff => coalescing_props().iter().all(|p| p.value == p.off),
        Kind::RssQueuesMax => rss_queue_props().iter().all(|p| p.value == p.off),
        Kind::UroOff => uro_state() == Some(false),
        Kind::RssBaseCpu(core) => { let st = rss_base_states(); !st.is_empty() && st.iter().all(|(_, b)| *b == *core) }
        Kind::RscOff => { let st = rsc_states(); !st.is_empty() && st.iter().all(|(_, on)| !*on) }
        Kind::HandwritingOff => !handwriting_installed(),
        Kind::ServicesOff { names, only_auto } => names.iter().filter_map(|n| service_start(n)).all(|v| if *only_auto { v != 2 } else { v == 4 }),
        Kind::WinFeaturesOff { features, caps } => win_features().is_some_and(|w| w.present(features, caps).is_empty()),
        Kind::BitLockerOff => win_features().and_then(|w| w.bitlocker).is_some_and(|(st, _)| st == "FullyDecrypted" || st == "DecryptionInProgress"),
        Kind::ReservedStorageOff => win_features().and_then(|w| w.reserved) == Some(false),
        Kind::DevicePowerOff => {
            let d = device_power_states();
            !d.is_empty() && d.iter().all(|(_, on)| !on)
        }
        Kind::VisualMin => visual_min_state().is_some_and(|v| v.iter().all(|on| !on)) && effective(&icons_only_reg()) == d(1),
        Kind::BlackDesktop => desktop_state().is_some_and(|(wall, colour, _)| wall.trim().is_empty() && colour.split_whitespace().collect::<Vec<_>>() == ["0", "0", "0"]),
        Kind::VisualFx => visual_fx_state().is_some_and(|v| v.iter().all(|on| !on)) && visual_fx_regs().iter().all(|r| effective(r) == r.on),
        Kind::QosFinals => qos_finals_on(),
        Kind::DefenderProcess => match finals {
            Some(f) => {
                let exes = finals_exes_in(f);
                let have = defender_proc_exclusions();
                !exes.is_empty() && exes.iter().all(|e| have.iter().any(|h| h.eq_ignore_ascii_case(e)))
            }
            None => false,
        },
        Kind::TrimOn => trim_disabled() == Some(0),
        Kind::ServiceOff(name) => service_start(name) == Some(4),
        Kind::DefenderLight => defender_scan().is_some_and(|(low, load)| low && load <= 30),
        Kind::RssOn => rss_states().iter().all(|(_, on)| *on),
        Kind::LastAccessOff => last_access().is_some_and(|v| v == 1 || v == 3),
        Kind::TcpAutotune => tcp_autotune().is_some_and(|v| v == "normal"),
        Kind::CompatClean => finals.as_ref().is_none_or(|f| compat_entries(f).is_empty()),
        Kind::SteamOverlayFinals => {
            let cfgs = crate::steam::finals_configs();
            !cfgs.is_empty()
                && cfgs.iter().all(|f| std::fs::read_to_string(f).ok().and_then(|t| crate::steam::get(&t, &crate::steam::app_path(), crate::steam::OVERLAY_KEY)).as_deref() == Some("0"))
        }
        Kind::TasksOff(list) => {
            let st = task_states(list);
            !st.is_empty() && st.iter().all(|(_, enabled)| !enabled)
        }
        Kind::PowerPlan => {
            let ours = matches!((&b.power_ours, active_plan()), (Some(o), Some(a)) if *o == a);
            // High performance / Ultimate / any plan that keeps the CPU at 100 % counts as optimized
            ours || min_cpu_state_ac() == Some(100)
        }
    }
}

// ---------------- restarts ----------------

/// Unix time (s) when Windows last really started. Shut down with Fast Startup on keeps the same
/// value, because GetTickCount64 includes the time spent in hibernation: only a real restart changes it.
pub fn boot_epoch() -> u64 {
    let up = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() } / 1000;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    now.saturating_sub(up)
}

/// seconds since Windows really started
pub fn uptime_secs() -> u64 {
    unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() / 1000 }
}

/// two boot times from different checks belong to the same Windows start (clock corrections allowed)
fn same_boot(a: u64, b: u64) -> bool {
    a.abs_diff(b) <= 600
}

/// Fast Startup on: "Shut down" then power on does not restart Windows' kernel
pub fn fast_startup_on() -> bool {
    reg::read(Root::HKLM, r"SYSTEM\CurrentControlSet\Control\Session Manager\Power", "HiberbootEnabled") == Val::Dword(1)
        && reg::read(Root::HKLM, r"SYSTEM\CurrentControlSet\Control\Power", "HibernateEnabled") != Val::Dword(0)
}

/// What still needs a restart, kept across app starts (%APPDATA%\FloppaBoost\restart.json).
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RestartState {
    /// restart boosts switched on or off: id -> Windows start in which that happened
    pub changed: BTreeMap<String, u64>,
    /// settings seen "switched on but not active yet": key -> first Windows start in which that was seen
    pub pending_seen: BTreeMap<String, u64>,
}

impl RestartState {
    pub fn load() -> Self {
        std::fs::read(data_dir().join("restart.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    fn save(&self) {
        let _ = std::fs::create_dir_all(data_dir());
        if let Ok(j) = serde_json::to_vec_pretty(self) {
            write_atomic(&data_dir().join("restart.json"), &j);
        }
    }
    pub fn note_change(&mut self, id: &str) {
        self.changed.insert(id.to_string(), boot_epoch());
        self.save();
    }
    /// boosts changed since the last real restart
    pub fn changed_now(&self) -> Vec<String> {
        let now = boot_epoch();
        self.changed.iter().filter(|(_, e)| same_boot(**e, now)).map(|(k, _)| k.clone()).collect()
    }
    /// `keys`: settings that are switched on but not active right now. Returns the ones that were
    /// already like that in an earlier Windows start, so a restart did not help.
    pub fn update_pending(&mut self, keys: &[String]) -> Vec<String> {
        let now = boot_epoch();
        let before = (self.changed.len(), self.pending_seen.clone());
        self.pending_seen.retain(|k, _| keys.contains(k));
        for k in keys {
            self.pending_seen.entry(k.clone()).or_insert(now);
        }
        self.changed.retain(|_, e| same_boot(*e, now));
        if before.0 != self.changed.len() || before.1 != self.pending_seen {
            self.save();
        }
        keys.iter().filter(|k| self.pending_seen.get(*k).is_some_and(|e| !same_boot(*e, now))).cloned().collect()
    }
}

// ---------------- first scan: what was already optimized before Floppa Boost ----------------

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FirstScan {
    pub date: String,
    /// tweak id -> was it already optimized the first time Floppa Boost looked
    pub state: BTreeMap<String, bool>,
}

impl FirstScan {
    /// Loads the first scan, or records it now. Tweaks added in later versions are recorded when first seen.
    pub fn load_or_record(tweaks: &[Tweak], states: &[bool]) -> Self {
        let path = data_dir().join("first_scan.json");
        let mut fs: FirstScan = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let mut changed = false;
        if fs.date.is_empty() {
            fs.date = today();
            changed = true;
        }
        for (t, on) in tweaks.iter().zip(states) {
            if !fs.state.contains_key(t.id) {
                fs.state.insert(t.id.to_string(), *on);
                changed = true;
            }
        }
        if changed {
            let _ = std::fs::create_dir_all(data_dir());
            if let Ok(j) = serde_json::to_vec_pretty(&fs) {
                let _ = std::fs::write(&path, j);
            }
        }
        fs
    }
}

fn today() -> String {
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    let mut st = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut st) };
    format!("{:04}-{:02}-{:02}", st.wYear, st.wMonth, st.wDay)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    On,
    Off,
    /// switched on, becomes active after a restart
    Pending,
    /// this PC can't use it (e.g. GPU without hardware scheduling)
    Unsupported,
}

/// Real state. For GPU scheduling the graphics kernel is asked directly, so a setting that is
/// already active is never switched on again (= no restart for nothing), and a setting that only
/// waits for a restart shows as "waiting for restart".
/// Status of every tweak, checked on several threads at once (the slow part is waiting for
/// PowerShell queries, which run fine side by side).
pub fn status_all(tweaks: &[Tweak], b: &Backup, finals: &Option<PathBuf>) -> Vec<Status> {
    let n = tweaks.len();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: std::sync::Mutex<Vec<Option<Status>>> = std::sync::Mutex::new((0..n).map(|_| None).collect());
    let workers = std::thread::available_parallelism().map(|p| p.get()).unwrap_or(4).clamp(2, 8);
    std::thread::scope(|sc| {
        for _ in 0..workers {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if i >= n {
                    break;
                }
                // a crash inside one check must not stop the others or leave the app "checking" forever
                let st = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| status(&tweaks[i], b, finals))).unwrap_or(Status::Unsupported);
                if let Ok(mut o) = out.lock() {
                    o[i] = Some(st);
                }
            });
        }
    });
    out.into_inner().unwrap_or_else(|e| e.into_inner()).into_iter().map(|s| s.unwrap_or(Status::Unsupported)).collect()
}

/// For boosts that change several adapters, devices or tasks: (item, already done) for each item.
/// None for every other kind of boost.
fn item_states(t: &Tweak) -> Option<Vec<(String, bool)>> {
    let props = |v: Vec<EeeProp>| v.into_iter().map(|p| (format!("{}/{}", p.adapter, p.keyword), p.value == p.off)).collect();
    Some(match &t.kind {
        Kind::NetPowerSaveOff => net_powersave().into_iter().map(|(n, on)| (n, !on)).collect(),
        Kind::EeeOff => props(eee_props()),
        Kind::WifiRoamLow => props(roam_props()),
        Kind::WifiMimoNoSmps => props(mimo_props()),
        Kind::WifiFastBand => props(band_props()),
        Kind::ChecksumOn => props(checksum_props()),
        Kind::IntModOff => props(intmod_props()),
        Kind::NicBuffersMax => props(nic_buffer_props()),
        Kind::FlowControlOff => props(flowctl_props()),
        Kind::LsoOff => props(lso_props()),
        Kind::PacketCoalescingOff => props(coalescing_props()),
        Kind::RssQueuesMax => props(rss_queue_props()),
        Kind::DevicePowerOff => device_power_states().into_iter().map(|(n, on)| (n, !on)).collect(),
        Kind::RssOn => rss_states(),
        Kind::TasksOff(list) => task_states(list).into_iter().map(|(k, enabled)| (k, !enabled)).collect(),
        _ => return None,
    })
}

/// Runs `f` for every item. An item that fails is remembered as refused, so the boost reports the
/// items that worked instead of staying "can be optimized" forever. Error only if nothing worked.
fn apply_each<T>(b: &mut Backup, id: &str, items: Vec<T>, key: impl Fn(&T) -> String, mut f: impl FnMut(&mut Backup, &T) -> Result<(), String>) -> Result<(), String> {
    let mut ok = 0usize;
    let mut first: Option<String> = None;
    for it in &items {
        match f(b, it) {
            Ok(()) => ok += 1,
            Err(e) => {
                b.refuse(id, &key(it));
                first.get_or_insert(e);
            }
        }
    }
    b.save();
    match first {
        Some(e) if ok == 0 => Err(e),
        _ => Ok(()),
    }
}

/// adapter advanced properties: backup list of the boost, old value saved before each change
fn apply_props(b: &mut Backup, t: &Tweak, props: Vec<EeeProp>) -> Result<(), String> {
    fn list<'a>(b: &'a mut Backup, k: &Kind) -> &'a mut Vec<(String, String, String)> {
        match k {
            Kind::EeeOff => &mut b.eee,
            Kind::WifiRoamLow => &mut b.wifi_roam,
            Kind::WifiMimoNoSmps => &mut b.wifi_mimo,
            Kind::WifiFastBand => &mut b.wifi_band,
            Kind::ChecksumOn => &mut b.checksum,
            Kind::IntModOff => &mut b.intmod,
            Kind::FlowControlOff => &mut b.flow_ctl,
            Kind::LsoOff => &mut b.lso,
            Kind::PacketCoalescingOff => &mut b.coalescing,
            Kind::RssQueuesMax => &mut b.rss_queues,
            _ => &mut b.nic_buffers,
        }
    }
    let todo: Vec<EeeProp> = props.into_iter().filter(|p| p.value != p.off && !b.is_refused(t.id, &format!("{}/{}", p.adapter, p.keyword))).collect();
    apply_each(b, t.id, todo, |p| format!("{}/{}", p.adapter, p.keyword), |b, p| {
        let l = list(b, &t.kind);
        if !l.iter().any(|(a, k, _)| *a == p.adapter && *k == p.keyword) {
            l.push((p.adapter.clone(), p.keyword.clone(), p.value.clone()));
        }
        b.save();
        set_adv(&p.adapter, &p.keyword, &p.off)
    })
}

/// Defender is not running (another antivirus is in charge). Updated by the status check.
static DEFENDER_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// a scheduled task Floppa Boost switched off (and saw off) that is on again: Windows or the task's
/// own program (e.g. Office's Click-to-Run) switches it back on, so it can't stay off on this PC
fn came_back(t: &Tweak, b: &Backup, key: &str, done: bool) -> bool {
    !done && matches!(t.kind, Kind::TasksOff(_)) && b.tasks.iter().any(|k| k == key)
}

/// a task boost whose tasks keep coming back: "Try again" is offered for it too
/// (no PowerShell: drawn every frame; only asked for rows that are already "not available")
pub fn keeps_coming_back(t: &Tweak, b: &Backup) -> bool {
    match t.kind {
        Kind::TasksOff(list) => list.iter().any(|(p, n)| b.tasks.iter().any(|k| *k == format!("{p}|{n}"))),
        _ => false,
    }
}

pub fn status(t: &Tweak, b: &Backup, finals: &Option<PathBuf>) -> Status {
    if matches!(t.kind, Kind::DefenderExclusion | Kind::DefenderLight | Kind::DefenderProcess) {
        DEFENDER_OFF.store(defender_scan().is_none(), std::sync::atomic::Ordering::SeqCst);
    }
    let reason = compute_reason(t);
    remember_reason(t.id, reason);
    if reason.is_some() && !b.has(t.id) {
        return Status::Unsupported;
    }
    match &t.kind {
        Kind::NetPowerSaveOff if net_powersave().is_empty() => return Status::Unsupported,
        Kind::EeeOff if eee_props().is_empty() && b.eee.is_empty() => return Status::Unsupported,
        Kind::WifiRoamLow if roam_props().is_empty() && b.wifi_roam.is_empty() => return Status::Unsupported,
        Kind::WifiMimoNoSmps if mimo_props().is_empty() && b.wifi_mimo.is_empty() => return Status::Unsupported,
        Kind::WifiFastBand if band_props().is_empty() && b.wifi_band.is_empty() => return Status::Unsupported,
        Kind::ChecksumOn if checksum_props().is_empty() && b.checksum.is_empty() => return Status::Unsupported,
        Kind::IntModOff if intmod_props().is_empty() && b.intmod.is_empty() => return Status::Unsupported,
        Kind::NicBuffersMax if nic_buffer_props().is_empty() && b.nic_buffers.is_empty() => return Status::Unsupported,
        Kind::FlowControlOff if flowctl_props().is_empty() && b.flow_ctl.is_empty() => return Status::Unsupported,
        Kind::LsoOff if lso_props().is_empty() && b.lso.is_empty() => return Status::Unsupported,
        Kind::PacketCoalescingOff if coalescing_props().is_empty() && b.coalescing.is_empty() => return Status::Unsupported,
        Kind::RssQueuesMax if rss_queue_props().is_empty() && b.rss_queues.is_empty() => return Status::Unsupported,
        Kind::UroOff if uro_state().is_none() && !b.uro_changed => return Status::Unsupported,
        Kind::RssBaseCpu(_) if rss_base_states().is_empty() && b.rss_base.is_empty() => return Status::Unsupported,
        Kind::RscOff if rsc_states().is_empty() && b.rsc.is_empty() => return Status::Unsupported,
        Kind::MmAgentOff(n) if mmagent(n).is_none() && !b.mmagent_off.iter().any(|x| x == n) => return Status::Unsupported,
        Kind::DevicePowerOff if device_power_states().is_empty() && b.device_power.is_empty() => return Status::Unsupported,
        Kind::PowerSetting { sub, settings, .. } if settings.iter().all(|st| power_setting_ac(sub, st).is_none()) => return Status::Unsupported,
        Kind::PowerMulti(list) if list.iter().all(|(sub, st, on)| multi_target(sub, st, *on).is_none()) => return Status::Unsupported,
        Kind::TrimOn if trim_disabled().is_none() => return Status::Unsupported,
        Kind::ServiceOff(name) if service_start(name).is_none() => return Status::Unsupported,
        Kind::DefenderLight if defender_scan().is_none() && b.defender_scan.is_none() => return Status::Unsupported,
        Kind::RssOn if rss_states().is_empty() && b.rss.is_empty() => return Status::Unsupported,
        Kind::CompatClean if finals.is_none() && b.compat.is_empty() => return Status::Unsupported,
        Kind::SteamOverlayFinals if b.steam_overlay.is_empty() && crate::steam::finals_configs().is_empty() => return Status::Unsupported,
        Kind::TcpAutotune if tcp_autotune().is_none() && b.tcp_autotune_old.is_none() => return Status::Unsupported,
        // several boosts share the task backup list: only this boost's own tasks count
        Kind::TasksOff(list) if task_states(list).is_empty() && !list.iter().any(|(p, n)| b.tasks.iter().any(|k| *k == format!("{p}|{n}"))) => {
            remember_reason(t.id, Some("Not needed: none of these scheduled tasks exist on this PC (the program they belong to isn't installed, or doesn't create them on your version)."));
            return Status::Unsupported;
        }
        _ => {}
    }
    if let Some(items) = item_states(t) {
        // nothing is done and Windows or the driver refused every item: not possible on this PC
        if !items.is_empty() && items.iter().all(|(k, done)| !*done && b.is_refused(t.id, k)) {
            return Status::Unsupported;
        }
        // every task that is still on was switched off before and came back: can't stay off here
        if !items.is_empty() && items.iter().any(|(k, done)| came_back(t, b, k, *done)) && items.iter().all(|(k, done)| *done || b.is_refused(t.id, k) || came_back(t, b, k, *done)) {
            remember_reason(t.id, Some("Can't stay off on this PC: Floppa Boost switched these tasks off, but Windows or the program they belong to switched them back on by itself. \"Try again\" tries once more; nothing else is changed."));
            return Status::Unsupported;
        }
    }
    if t.id == "hags" {
        let reg_on = reg::read(Root::HKLM, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode") == Val::Dword(2);
        return match crate::checks::hags_runtime() {
            Some(h) if !h.supported => Status::Unsupported,
            Some(h) if h.enabled => Status::On,
            Some(_) => if reg_on { Status::Pending } else { Status::Off },
            None => if reg_on { Status::On } else { Status::Off },
        };
    }
    if is_on(t, b, finals) {
        Status::On
    } else if is_queued(t, b) {
        Status::Pending
    } else {
        Status::Off
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// switched on, active after the next restart
    WaitingRestart,
    /// not available on this PC
    NotSupported,
    /// optimized, and Floppa Boost never changed it
    AlreadyOptimized,
    /// optimized by Floppa Boost (original value is in the backup)
    ByBoost,
    /// not optimized yet
    CanOptimize,
}

pub fn origin(t: &Tweak, st: Status, b: &Backup) -> Origin {
    if st == Status::Pending {
        return Origin::WaitingRestart;
    }
    if st == Status::Unsupported {
        return Origin::NotSupported;
    }
    let on = st == Status::On;
    if !on {
        Origin::CanOptimize
    } else if b.has(t.id) {
        Origin::ByBoost
    } else {
        Origin::AlreadyOptimized
    }
}

pub struct WindowsInfo {
    pub version: String,
}

pub fn windows_info() -> WindowsInfo {
    let k = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let get = |n: &str| match reg::read(Root::HKLM, k, n) {
        Val::Str(s) => s,
        Val::Dword(d) => d.to_string(),
        _ => String::new(),
    };
    let build: u32 = get("CurrentBuildNumber").parse().unwrap_or(0);
    let name = if build >= 22000 { "Windows 11" } else { "Windows 10" };
    WindowsInfo { version: format!("{name} {} (build {}.{})", get("DisplayVersion"), build, get("UBR")) }
}

pub fn apply(t: &Tweak, b: &mut Backup, finals: &Option<PathBuf>) -> Result<(), String> {
    use std::sync::atomic::Ordering;
    if reconnects(t) && NET_LATER.load(Ordering::SeqCst) && !NET_HEADLESS.load(Ordering::SeqCst) {
        if !is_queued(t, b) {
            b.net_queue.push(t.id.to_string());
        }
        b.save();
        if let Err(e) = schedule_net_task() {
            b.net_queue.retain(|x| x != t.id);
            b.save();
            return Err(format!("couldn't set it up for after the restart ({e})"));
        }
        return Ok(());
    }
    cache_clear();
    let r = apply_inner(t, b, finals);
    cache_clear();
    r
}

fn apply_inner(t: &Tweak, b: &mut Backup, finals: &Option<PathBuf>) -> Result<(), String> {
    match &t.kind {
        Kind::Reg(sets) => {
            for r in sets {
                b.reg.entry(reg_key(t.id, r)).or_insert_with(|| reg::read(r.root, r.path, r.name));
            }
            b.save();
            for r in sets {
                reg::write(r.root, r.path, r.name, &r.on)?;
            }
        }
        Kind::DxGlobal { key, on, .. } => {
            if !b.dx.contains_key(t.id) {
                let old = dx_get().into_iter().find(|(k, _)| k == key).map(|(_, v)| v);
                b.dx.insert(t.id.to_string(), old);
                b.save();
            }
            dx_set(key, Some(on))?;
        }
        Kind::GpuPrefFinals => {
            let f = finals.as_ref().ok_or("THE FINALS was not found. Enter its folder in THE FINALS tab.")?;
            let exes = finals_exes_in(f);
            for p in &exes {
                b.gpu_multi.entry(p.clone()).or_insert_with(|| reg::read(Root::HKCU, DX_KEY, p));
            }
            b.save();
            for p in &exes {
                let cur = match reg::read(Root::HKCU, DX_KEY, p) {
                    Val::Str(s) => s,
                    _ => String::new(),
                };
                reg::write(Root::HKCU, DX_KEY, p, &Val::Str(dx_merge(&cur, "GpuPreference", "2")))?;
            }
        }
        Kind::PowerSetting { .. } | Kind::PowerMulti(_) | Kind::PowerModeBest | Kind::AccessKeys | Kind::HibernateOff | Kind::AnimationsOff | Kind::NetPowerSaveOff | Kind::EeeOff | Kind::TrimOn | Kind::ServiceOff(_) | Kind::TasksOff(_) | Kind::DefenderLight | Kind::RssOn | Kind::LastAccessOff | Kind::TcpAutotune | Kind::WifiRoamLow | Kind::WifiMimoNoSmps | Kind::WifiFastBand | Kind::QosFinals | Kind::ChecksumOn | Kind::IntModOff | Kind::VisualFx | Kind::VisualMin | Kind::BlackDesktop | Kind::DevicePowerOff | Kind::NicBuffersMax | Kind::HandwritingOff | Kind::ServicesOff { .. } | Kind::WinFeaturesOff { .. } | Kind::BitLockerOff | Kind::ReservedStorageOff | Kind::MmAgentOff(_) | Kind::FlowControlOff | Kind::UroOff | Kind::RssBaseCpu(_) | Kind::RscOff | Kind::LsoOff | Kind::PacketCoalescingOff | Kind::RssQueuesMax => apply_extra(t, b)?,
        Kind::SteamOverlayFinals => {
            use crate::steam;
            if steam::steam_running() {
                return Err("close Steam completely first (right-click its tray icon > Exit): Steam saves this setting when it exits and would undo the change".into());
            }
            let cfgs = steam::finals_configs();
            if cfgs.is_empty() {
                return Err("no Steam account on this PC has THE FINALS".into());
            }
            for f in cfgs {
                let text = std::fs::read_to_string(&f).map_err(|e| format!("couldn't read {}: {e}", f.display()))?;
                let key = f.to_string_lossy().into_owned();
                if !b.steam_overlay.iter().any(|(p, _)| *p == key) {
                    // a full copy of the file before the first change, next to the backup
                    let acct = f.parent().and_then(|c| c.parent()).and_then(|a| a.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    let _ = std::fs::create_dir_all(data_dir());
                    let _ = std::fs::copy(&f, data_dir().join(format!("steam_localconfig_{acct}.vdf")));
                    let old = steam::get(&text, &steam::app_path(), steam::OVERLAY_KEY).unwrap_or_default();
                    b.steam_overlay.push((key, old));
                    b.save();
                }
                let new = steam::set(&text, &steam::app_path(), steam::OVERLAY_KEY, Some("0")).ok_or("Steam's settings file doesn't look as expected (no per-game section), nothing was changed")?;
                steam::write(&f, &new)?;
            }
        }
        Kind::CompatClean => {
            let f = finals.as_ref().ok_or("THE FINALS was not found. Enter its folder in THE FINALS tab.")?;
            for (root, name, old, cleaned) in compat_entries(f) {
                let key = format!("{}|{}", if matches!(root, Root::HKLM) { "HKLM" } else { "HKCU" }, name);
                b.compat.entry(key).or_insert(Val::Str(old));
                b.save();
                let v = if cleaned.trim().is_empty() || cleaned.trim() == "~" { Val::Missing } else { Val::Str(cleaned) };
                reg::write(root, COMPAT_KEY, &name, &v)?;
            }
        }
        Kind::DefenderProcess => {
            let f = finals.as_ref().ok_or("THE FINALS was not found. Enter its folder in THE FINALS tab.")?;
            let have = defender_proc_exclusions();
            for exe in finals_exes_in(f) {
                if have.iter().any(|h| h.eq_ignore_ascii_case(&exe)) {
                    continue; // yours already: never removed later
                }
                ps(&format!("Add-MpPreference -ExclusionProcess '{}'", exe.replace('\'', "''")))?;
                b.defender_proc_added.push(exe);
                b.save();
            }
        }
        Kind::DefenderExclusion => {
            let f = finals.as_ref().ok_or("THE FINALS was not found. Enter its folder in THE FINALS tab.")?;
            let have = defender_exclusions();
            for target in defender_targets(f) {
                if have.iter().any(|h| h.trim_end_matches('\\').eq_ignore_ascii_case(target.trim_end_matches('\\'))) {
                    continue; // already excluded by you: leave it, and never remove it later
                }
                ps(&format!("Add-MpPreference -ExclusionPath '{}'", target.replace('\'', "''")))?;
                b.defender_added.push(target);
                b.save();
            }
        }
        Kind::PowerPlan => {
            let prev = active_plan().ok_or("could not read the active power plan")?;
            let ours = match &b.power_ours {
                Some(g) if plan_exists(g) => g.clone(),
                _ => {
                    let out = powercfg(&["/duplicatescheme", ULTIMATE])?;
                    let g = find_guid(&out).ok_or("Windows did not create the plan (this PC may only allow the Balanced plan)")?;
                    let _ = powercfg(&["/changename", &g, "Floppa Boost (Ultimate Performance)"]);
                    g
                }
            };
            if prev != ours && b.power_prev.is_none() {
                b.power_prev = Some(prev);
            }
            b.power_ours = Some(ours.clone());
            b.save();
            powercfg(&["/setactive", &ours])?;
        }
    }
    after_change(t);
    Ok(())
}

fn apply_extra(t: &Tweak, b: &mut Backup) -> Result<(), String> {
    match &t.kind {
        Kind::MmAgentOff(n) => {
            if mmagent(n).ok_or("Windows didn't report its memory manager settings")? {
                if !b.mmagent_off.iter().any(|x| x == n) {
                    b.mmagent_off.push(n.to_string());
                    b.save();
                }
                ps(&format!("Disable-MMAgent -{n}")).map_err(|e| format!("Windows refused it ({e})"))?;
                cache_clear();
            }
        }
        Kind::FlowControlOff => apply_props(b, t, flowctl_props())?,
        Kind::LsoOff => apply_props(b, t, lso_props())?,
        Kind::PacketCoalescingOff => apply_props(b, t, coalescing_props())?,
        Kind::RssQueuesMax => apply_props(b, t, rss_queue_props())?,
        Kind::UroOff => {
            if uro_state().ok_or("this Windows has no UDP receive coalescing setting")? {
                b.uro_changed = true;
                b.save();
                netsh_uro("disabled")?;
            }
        }
        Kind::RssBaseCpu(core) => {
            let todo: Vec<(String, u32)> = rss_base_states().into_iter().filter(|(n, bse)| bse != core && !b.is_refused(t.id, n)).collect();
            apply_each(b, t.id, todo, |(n, _)| n.clone(), |b, (name, old)| {
                if !b.rss_base.iter().any(|(a, _)| a == name) {
                    b.rss_base.push((name.clone(), old.to_string()));
                    b.save();
                }
                ps(&format!("Set-NetAdapterRss -Name '{}' -BaseProcessorNumber {}", name.replace('\'', "''"), core))?;
                Ok(())
            })?;
        }
        Kind::RscOff => {
            let todo: Vec<String> = rsc_states().into_iter().filter(|(n, on)| *on && !b.is_refused(t.id, n)).map(|(n, _)| n).collect();
            apply_each(b, t.id, todo, |n| n.clone(), |b, name| {
                ps(&format!("Disable-NetAdapterRsc -Name '{}'", name.replace('\'', "''")))?;
                if !b.rsc.contains(name) {
                    b.rsc.push(name.clone());
                }
                Ok(())
            })?;
        }
        Kind::PowerSetting { sub, settings, on, .. } => {
            let plan = active_plan().ok_or("could not read the active power plan")?;
            let mut any = false;
            for st in settings.iter() {
                let Some(old) = power_setting_ac(sub, st) else { continue };
                any = true;
                let key = format!("{}|{st}", t.id);
                if !b.power_settings.contains_key(&key) && !b.power_settings.contains_key(t.id) {
                    b.power_settings.insert(key, (plan.clone(), old));
                    b.save();
                }
                powercfg(&["/setacvalueindex", "SCHEME_CURRENT", sub, st, &on.to_string()])?;
            }
            if !any {
                return Err("this power setting doesn't exist on this PC".into());
            }
            powercfg(&["/setactive", "SCHEME_CURRENT"])?;
        }
        Kind::PowerMulti(list) => {
            let plan = active_plan().ok_or("could not read the active power plan")?;
            let mut any = false;
            for (sub, st, on) in list.iter() {
                let Some(on) = multi_target(sub, st, *on) else { continue };
                let Some(old) = power_setting_ac(sub, st) else { continue };
                any = true;
                let key = format!("{}|{st}", t.id);
                if let std::collections::btree_map::Entry::Vacant(e) = b.power_settings.entry(key) {
                    e.insert((plan.clone(), old));
                    b.save();
                }
                powercfg(&["/setacvalueindex", "SCHEME_CURRENT", sub, st, &on.to_string()])?;
            }
            if !any {
                return Err("these power settings don't exist on this PC".into());
            }
            powercfg(&["/setactive", "SCHEME_CURRENT"])?;
        }
        Kind::PowerModeBest => {
            if b.power_mode_prev.is_none() {
                b.power_mode_prev = Some(guid_str(&power_mode().unwrap_or(BALANCED_MODE)));
                b.save();
            }
            set_power_mode(&BEST_PERF)?;
        }
        Kind::AccessKeys => {
            if b.access.is_none() {
                b.access = Some(access_flags().ok_or("could not read the keyboard accessibility settings")?);
                b.save();
            }
            set_access([0, 0, 0])?;
        }
        Kind::NetPowerSaveOff => {
            let todo: Vec<String> = net_powersave().into_iter().filter(|(n, on)| *on && !b.is_refused(t.id, n)).map(|(n, _)| n).collect();
            apply_each(b, t.id, todo, |n| n.clone(), |b, name| {
                ps(&format!("$p = Get-NetAdapterPowerManagement -Name '{}'; $p.AllowComputerToTurnOffDevice = 'Disabled'; $p | Set-NetAdapterPowerManagement", name.replace('\'', "''")))?;
                if !b.net_powersave.contains(name) {
                    b.net_powersave.push(name.clone());
                }
                Ok(())
            })?;
        }
        Kind::EeeOff => apply_props(b, t, eee_props())?,
        Kind::QosFinals => {
            if b.qos_nla.is_none() {
                b.qos_nla = Some(reg::read(Root::HKLM, QOS_KEY, "Do not use NLA"));
                b.save();
            }
            reg::write(Root::HKLM, QOS_KEY, "Do not use NLA", &Val::Str("1".into()))?;
            let mut cmd = String::from("Get-NetQosPolicy -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'Floppa Boost THE FINALS*' } | Remove-NetQosPolicy -Confirm:$false -ErrorAction SilentlyContinue; ");
            // policy names may not contain \ ( ) / # * [ ]
            for exe in ["Discovery.exe", "Discovery-d.exe", "Discovery-e.exe"] {
                let label = exe.trim_end_matches(".exe");
                cmd.push_str(&format!("New-NetQosPolicy -Name 'Floppa Boost THE FINALS {label}' -AppPathNameMatchCondition '{exe}' -IPProtocolMatchCondition Both -NetworkProfile All -DSCPAction 46 -ErrorAction Stop | Out-Null; "));
            }
            ps(&cmd)?;
        }
        Kind::DevicePowerOff => {
            // remember every device that is on right now before touching anything
            for (name, on) in device_power_states() {
                if on && !b.device_power.contains(&name) {
                    b.device_power.push(name);
                }
            }
            b.save();
            let out = ps(&format!("{DEVICE_POWER_QUERY} | Where-Object Enable | ForEach-Object {{ $n = $_.InstanceName; try {{ Set-CimInstance -InputObject $_ -Property @{{ Enable = $false }} -ErrorAction Stop; 'ok|' + $n }} catch {{ 'err|' + $n }} }}"))?;
            let done = out.lines().filter(|l| l.trim().starts_with("ok|")).count();
            let mut failed = 0;
            for n in out.lines().filter_map(|l| l.trim().strip_prefix("err|")) {
                // some devices don't allow it (their driver decides): leave them out from now on
                b.refuse(t.id, n);
                failed += 1;
            }
            b.save();
            if done == 0 && failed > 0 {
                return Err("Windows refused to change the device power settings".into());
            }
        }
        Kind::VisualMin => {
            if b.visual_min.is_none() {
                b.visual_min = Some(visual_min_state().ok_or("could not read the visual effect settings")?);
            }
            let r = icons_only_reg();
            b.reg.entry(reg_key(t.id, &r)).or_insert_with(|| reg::read(r.root, r.path, r.name));
            b.save();
            set_visual_min(&[false; 4])?;
            reg::write(r.root, r.path, r.name, &r.on)?;
        }
        Kind::BlackDesktop => {
            if b.black_desktop.is_none() {
                b.black_desktop = Some(desktop_state().ok_or("could not read the desktop background settings")?);
                b.save();
            }
            set_desktop("", "0 0 0", Some(1))?;
        }
        Kind::VisualFx => {
            if b.visual_fx.is_none() {
                b.visual_fx = Some(visual_fx_state().ok_or("could not read the visual effect settings")?);
            }
            for r in visual_fx_regs() {
                b.reg.entry(reg_key(t.id, &r)).or_insert_with(|| reg::read(r.root, r.path, r.name));
            }
            b.save();
            set_visual_fx(&[false; VFX_SPI.len() + 1])?;
            for r in visual_fx_regs() {
                reg::write(r.root, r.path, r.name, &r.on)?;
            }
        }
        Kind::NicBuffersMax => apply_props(b, t, nic_buffer_props())?,
        Kind::IntModOff => apply_props(b, t, intmod_props())?,
        Kind::ChecksumOn => apply_props(b, t, checksum_props())?,
        Kind::WifiRoamLow => apply_props(b, t, roam_props())?,
        Kind::WifiMimoNoSmps => apply_props(b, t, mimo_props())?,
        Kind::WifiFastBand => apply_props(b, t, band_props())?,
        Kind::RssOn => {
            let todo: Vec<String> = rss_states().into_iter().filter(|(n, on)| !*on && !b.is_refused(t.id, n)).map(|(n, _)| n).collect();
            apply_each(b, t.id, todo, |n| n.clone(), |b, name| {
                if name == "*global*" {
                    ps("Set-NetOffloadGlobalSetting -ReceiveSideScaling Enabled")?;
                } else {
                    ps(&format!("Enable-NetAdapterRss -Name '{}'", name.replace('\'', "''")))?;
                }
                if !b.rss.contains(name) {
                    b.rss.push(name.clone());
                }
                Ok(())
            })?;
        }
        Kind::TcpAutotune => {
            let cur = tcp_autotune().ok_or("Windows didn't report the TCP auto-tuning level")?;
            if b.tcp_autotune_old.is_none() && cur != "normal" {
                b.tcp_autotune_old = Some(cur);
                b.save();
            }
            netsh_autotune("normal")?;
        }
        Kind::LastAccessOff => {
            if b.last_access_old.is_none() {
                b.last_access_old = Some(last_access().unwrap_or(2));
                b.save();
            }
            fsutil_set("disablelastaccess", 1)?;
        }
        Kind::DefenderLight => {
            let cur = defender_scan().ok_or("Windows Defender isn't active (another antivirus?)")?;
            if b.defender_scan.is_none() {
                b.defender_scan = Some(cur);
                b.save();
            }
            ps("Set-MpPreference -EnableLowCpuPriority $true -ScanAvgCPULoadFactor 30")?;
        }
        Kind::ServiceOff(name) => svc_disable(name, b)?,
        Kind::ServicesOff { names, only_auto } => {
            let todo: Vec<String> = names
                .iter()
                .filter(|n| service_start(n).is_some_and(|v| if *only_auto { v == 2 } else { v != 4 }))
                .map(|n| n.to_string())
                .filter(|n| !b.is_refused(t.id, n))
                .collect();
            apply_each(b, t.id, todo, |n| n.clone(), |b, n| svc_disable(n, b))?;
        }
        Kind::WinFeaturesOff { features, caps } => {
            let w = load_win_features().ok_or("Windows didn't say which features are installed (try again in a minute)")?;
            let todo: Vec<String> = w.present(features, caps).into_iter().filter(|k| !b.is_refused(t.id, k)).collect();
            let r = apply_each(b, t.id, todo, |k| k.clone(), |b, k| {
                let (kind, name) = k.split_at(2);
                let q = name.replace('\'', "''");
                let cmd = if kind == "f:" {
                    format!("Disable-WindowsOptionalFeature -Online -FeatureName '{q}' -NoRestart -WarningAction SilentlyContinue | Out-Null")
                } else {
                    format!("Remove-WindowsCapability -Online -Name '{q}' -WarningAction SilentlyContinue | Out-Null")
                };
                ps_long(&cmd)?;
                let key = format!("{}|{k}", t.id);
                if !b.win_features.contains(&key) {
                    b.win_features.push(key);
                }
                b.save();
                Ok(())
            });
            reload_win_features();
            r?;
        }
        Kind::BitLockerOff => {
            let w = load_win_features().ok_or("Windows didn't say whether the drive is encrypted (try again in a minute)")?;
            let (st, method) = w.bitlocker.ok_or("BitLocker isn't available on this Windows")?;
            if b.bitlocker_was.is_none() {
                b.bitlocker_was = Some(format!("{st} {method}"));
                b.save();
            }
            ps_long("Disable-BitLocker -MountPoint $env:SystemDrive -WarningAction SilentlyContinue | Out-Null")?;
            reload_win_features();
        }
        Kind::ReservedStorageOff => {
            if b.reserved_was_on.is_none() {
                b.reserved_was_on = Some(true);
                b.save();
            }
            let r = ps_long("Set-WindowsReservedStorageState -State Disabled -WarningAction SilentlyContinue | Out-Null");
            reload_win_features();
            r.map_err(|e| if e.to_lowercase().contains("in use") || e.contains("0x800f0975") {
                "Windows is using the reserved space for an update right now. Install pending updates, restart, then try again.".to_string()
            } else { e })?;
        }
        Kind::TasksOff(list) => {
            let states = task_states(list);
            if states.is_empty() {
                return Err("none of these scheduled tasks exist on this PC, so there is nothing to switch off".into());
            }
            let todo: Vec<String> = states.into_iter().filter(|(k, enabled)| *enabled && !b.is_refused(t.id, k)).map(|(k, _)| k).collect();
            apply_each(b, t.id, todo, |k| k.clone(), |b, key| {
                let (path, name) = key.split_once('|').unwrap_or(("", ""));
                let (p, n) = (path.replace('\'', "''"), name.replace('\'', "''"));
                // read the state back in the same run: some tasks report success but stay on (protected,
                // or their program switches them straight back on). Then say so instead of failing silently.
                let out = ps(&format!("Disable-ScheduledTask -TaskPath '{p}' -TaskName '{n}' | Out-Null; Start-Sleep -Seconds 3; [int](Get-ScheduledTask -TaskPath '{p}' -TaskName '{n}').State"))?;
                if !b.tasks.contains(key) {
                    b.tasks.push(key.clone());
                }
                if out.trim() != "1" {
                    return Err(format!("Windows kept the task \"{name}\" switched on (it is protected, or its program switches it back on)"));
                }
                Ok(())
            })?;
        }
        Kind::TrimOn => {
            if b.trim_old.is_none() {
                b.trim_old = trim_disabled();
                b.save();
            }
            fsutil_trim(0)?;
        }
        Kind::AnimationsOff => {
            if b.animations.is_none() {
                b.animations = Some(animations().unwrap_or((true, true)));
                b.save();
            }
            set_animations(false, false)?;
        }
        Kind::HandwritingOff => {
            if b.handwriting_caps.is_none() {
                b.handwriting_caps = Some(handwriting_caps()?);
                b.save();
            }
            remove_handwriting()?;
        }
        Kind::HibernateOff => {
            if b.hibernate_was_on.is_none() {
                b.hibernate_was_on = Some(hibernate_on().unwrap_or(true));
                b.save();
            }
            powercfg(&["/hibernate", "off"])?;
        }
        _ => {}
    }
    Ok(())
}

fn revert_extra(t: &Tweak, b: &mut Backup) -> Result<(), String> {
    match &t.kind {
        Kind::MmAgentOff(n) => {
            // Windows' default is on: switch it back on if Floppa Boost (or nothing) turned it off
            ps(&format!("Enable-MMAgent -{n}")).map_err(|e| format!("Windows refused it ({e})"))?;
            b.mmagent_off.retain(|x| x != n);
            cache_clear();
        }
        Kind::FlowControlOff => {
            restore_list(&mut b.flow_ctl, |(a, _, _)| adapter_gone(a), |(a, k, v)| set_adv(a, k, v))?;
        }
        Kind::PacketCoalescingOff => {
            restore_list(&mut b.coalescing, |(a, _, _)| adapter_gone(a), |(a, k, v)| set_adv(a, k, v))?;
        }
        Kind::LsoOff => {
            restore_list(&mut b.lso, |(a, _, _)| adapter_gone(a), |(a, k, v)| set_adv(a, k, v))?;
        }
        Kind::RssQueuesMax => {
            restore_list(&mut b.rss_queues, |(a, _, _)| adapter_gone(a), |(a, k, v)| set_adv(a, k, v))?;
        }
        Kind::UroOff => {
            netsh_uro("default")?;
            b.uro_changed = false;
        }
        Kind::RssBaseCpu(_) => {
            restore_list(&mut b.rss_base, |(a, _)| adapter_gone(a), |(name, old)| {
                ps(&format!("Set-NetAdapterRss -Name '{}' -BaseProcessorNumber {}", name.replace('\'', "''"), old)).map(|_| ())
            })?;
        }
        Kind::RscOff => {
            restore_list(&mut b.rsc, |n| adapter_gone(n), |name| {
                ps(&format!("Enable-NetAdapterRsc -Name '{}'", name.replace('\'', "''"))).map(|_| ())
            })?;
        }
        Kind::PowerSetting { sub, settings, default_off, .. } => {
            // back to the old value on the plan it was changed on (Windows default if no backup)
            for (i, st) in settings.iter().enumerate() {
                let key = format!("{}|{st}", t.id);
                let saved = b.power_settings.remove(&key).or_else(|| if i == 0 { b.power_settings.remove(t.id) } else { None });
                if saved.is_none() && power_setting_ac(sub, st).is_none() {
                    continue;
                }
                let (plan, old) = saved.unwrap_or_else(|| ("SCHEME_CURRENT".into(), *default_off));
                let plan = if plan_exists(&plan) { plan } else { "SCHEME_CURRENT".into() };
                powercfg(&["/setacvalueindex", &plan, sub, st, &old.to_string()])?;
            }
            powercfg(&["/setactive", "SCHEME_CURRENT"])?;
        }
        Kind::PowerMulti(list) => {
            for (sub, st, _) in list.iter() {
                let key = format!("{}|{st}", t.id);
                let Some((plan, old)) = b.power_settings.remove(&key) else { continue };
                let plan = if plan_exists(&plan) { plan } else { "SCHEME_CURRENT".into() };
                powercfg(&["/setacvalueindex", &plan, sub, st, &old.to_string()])?;
            }
            powercfg(&["/setactive", "SCHEME_CURRENT"])?;
        }
        Kind::PowerModeBest => {
            let prev = b.power_mode_prev.take().and_then(|g| parse_guid(&g)).unwrap_or(BALANCED_MODE);
            set_power_mode(&prev)?;
        }
        Kind::AccessKeys => {
            // Windows default: all three shortcuts on
            let old = b.access.take().unwrap_or([HOTKEYACTIVE; 3]);
            set_access(old)?;
        }
        Kind::NetPowerSaveOff => {
            restore_list(&mut b.net_powersave, |n| adapter_gone(n), |name| {
                ps(&format!("$p = Get-NetAdapterPowerManagement -Name '{}'; $p.AllowComputerToTurnOffDevice = 'Enabled'; $p | Set-NetAdapterPowerManagement", name.replace('\'', "''"))).map(|_| ())
            })?;
        }
        Kind::EeeOff => {
            restore_list(&mut b.eee, |(a, _, _)| adapter_gone(a), |(a, k, v)| set_adv(a, k, v))?;
        }
        Kind::QosFinals => {
            ps("Get-NetQosPolicy -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'Floppa Boost THE FINALS*' } | Remove-NetQosPolicy -Confirm:$false -ErrorAction SilentlyContinue")?;
            let old = b.qos_nla.take().unwrap_or(Val::Missing);
            reg::write(Root::HKLM, QOS_KEY, "Do not use NLA", &old)?;
        }
        Kind::DevicePowerOff => {
            if !b.device_power.is_empty() {
                let list: Vec<String> = b.device_power.iter().map(|n| format!("'{}'", n.replace('\'', "''"))).collect();
                ps(&format!(
                    "$want = @({}); Get-CimInstance -Namespace root\\wmi -ClassName MSPower_DeviceEnable -ErrorAction Stop | Where-Object {{ $want -contains $_.InstanceName }} | ForEach-Object {{ try {{ Set-CimInstance -InputObject $_ -Property @{{ Enable = $true }} -ErrorAction Stop }} catch {{}} }}",
                    list.join(",")
                ))?;
                b.device_power.clear();
            }
        }
        Kind::VisualMin => {
            let r = icons_only_reg();
            let k = reg_key(t.id, &r);
            let old = b.reg.get(&k).cloned().unwrap_or(r.default_off.clone());
            reg::write(r.root, r.path, r.name, &old)?;
            b.reg.remove(&k);
            let old = b.visual_min.take().unwrap_or_else(|| vec![true; 4]);
            set_visual_min(&old)?;
        }
        Kind::BlackDesktop => {
            if let Some((wall, colour, kind)) = b.black_desktop.take() {
                set_desktop(&wall, &colour, kind)?;
            }
        }
        Kind::VisualFx => {
            // registry values first (also the ones version 0.42 to 0.45 saved), then the live effects
            let prefix = format!("{}|", t.id);
            let keys: Vec<String> = b.reg.keys().filter(|k| k.starts_with(&prefix)).cloned().collect();
            for k in keys {
                let p: Vec<&str> = k.splitn(4, '|').collect();
                if p.len() == 4 {
                    let root = match p[1] {
                        "HKLM" => Root::HKLM,
                        "HKU" => Root::HKU,
                        _ => Root::HKCU,
                    };
                    if let Some(old) = b.reg.get(&k).cloned() {
                        reg::write(root, p[2], p[3], &old)?;
                    }
                }
                b.reg.remove(&k);
            }
            let old = b.visual_fx.take().unwrap_or_else(|| vec![true; VFX_SPI.len() + 1]);
            set_visual_fx(&old)?;
        }
        Kind::NicBuffersMax => {
            restore_list(&mut b.nic_buffers, |(a, _, _)| adapter_gone(a), |(a, k, v)| set_adv(a, k, v))?;
        }
        Kind::IntModOff => {
            restore_list(&mut b.intmod, |(a, _, _)| adapter_gone(a), |(a, k, v)| set_adv(a, k, v))?;
        }
        Kind::ChecksumOn => {
            restore_list(&mut b.checksum, |(a, _, _)| adapter_gone(a), |(a, k, v)| set_adv(a, k, v))?;
        }
        Kind::WifiMimoNoSmps => {
            restore_list(&mut b.wifi_mimo, |(a, _, _)| adapter_gone(a), |(a, k, v)| set_adv(a, k, v))?;
        }
        Kind::WifiFastBand => {
            restore_list(&mut b.wifi_band, |(a, _, _)| adapter_gone(a), |(a, k, v)| set_adv(a, k, v))?;
        }
        Kind::WifiRoamLow => {
            restore_list(&mut b.wifi_roam, |(a, _, _)| adapter_gone(a), |(a, k, v)| set_adv(a, k, v))?;
        }
        Kind::RssOn => {
            restore_list(&mut b.rss, |n| n != "*global*" && adapter_gone(n), |name| {
                if name == "*global*" {
                    ps("Set-NetOffloadGlobalSetting -ReceiveSideScaling Disabled").map(|_| ())
                } else {
                    ps(&format!("Disable-NetAdapterRss -Name '{}'", name.replace('\'', "''"))).map(|_| ())
                }
            })?;
        }
        Kind::TcpAutotune => {
            if let Some(old) = b.tcp_autotune_old.take() {
                netsh_autotune(&old)?;
            }
        }
        Kind::LastAccessOff => {
            let old = b.last_access_old.take().unwrap_or(2);
            fsutil_set("disablelastaccess", old)?;
        }
        Kind::DefenderLight => {
            let (low, load) = b.defender_scan.take().unwrap_or((false, 50));
            ps(&format!("Set-MpPreference -EnableLowCpuPriority ${} -ScanAvgCPULoadFactor {}", if low { "true" } else { "false" }, load.clamp(5, 100)))?;
        }
        Kind::ServiceOff(name) => svc_restore(name, b)?,
        Kind::ServicesOff { names, .. } => {
            let mut first_err = None;
            let todo: Vec<&str> = names.iter().copied().filter(|n| b.services.contains_key(*n)).collect();
            for n in todo {
                if let Err(e) = svc_restore(n, b) {
                    first_err.get_or_insert(e);
                }
            }
            if let Some(e) = first_err {
                return Err(e);
            }
        }
        Kind::WinFeaturesOff { .. } => {
            let p = format!("{}|", t.id);
            let mine: Vec<String> = b.win_features.iter().filter(|k| k.starts_with(&p)).cloned().collect();
            let mut first_err = None;
            for key in mine {
                let k = &key[p.len()..];
                let (kind, name) = k.split_at(2);
                let q = name.replace('\'', "''");
                let cmd = if kind == "f:" {
                    format!("Enable-WindowsOptionalFeature -Online -FeatureName '{q}' -All -NoRestart -WarningAction SilentlyContinue | Out-Null")
                } else {
                    format!("Add-WindowsCapability -Online -Name '{q}' -WarningAction SilentlyContinue | Out-Null")
                };
                match ps_long(&cmd) {
                    Ok(_) => {
                        b.win_features.retain(|x| x != &key);
                        b.save();
                    }
                    Err(e) => {
                        first_err.get_or_insert(if kind == "c:" { format!("{e} (getting it back needs Windows Update: are you online?)") } else { e });
                    }
                }
            }
            reload_win_features();
            if let Some(e) = first_err {
                return Err(e);
            }
        }
        Kind::BitLockerOff => {
            // turning encryption on again is left to Windows' own settings, which save the recovery key properly
            let _ = crate::run::run("control.exe", &["/name", "Microsoft.BitLockerDriveEncryption"], 10);
            b.bitlocker_was = None;
            b.save();
            return Err("Turn encryption back on in the window that just opened. Windows then saves your recovery key properly (Floppa Boost doesn't handle recovery keys).".into());
        }
        Kind::ReservedStorageOff => {
            ps_long("Set-WindowsReservedStorageState -State Enabled -WarningAction SilentlyContinue | Out-Null")?;
            b.reserved_was_on = None;
            reload_win_features();
        }
        Kind::TasksOff(list) => {
            // only this boost's tasks (the telemetry and the diagnostic boost share one backup list)
            let mine: Vec<String> = list.iter().map(|(p, n)| format!("{p}|{n}")).collect();
            let existing: Vec<String> = task_states(list).into_iter().map(|(k, _)| k).collect();
            let (mut todo, keep): (Vec<String>, Vec<String>) = std::mem::take(&mut b.tasks).into_iter().partition(|k| mine.contains(k));
            let r = restore_list(&mut todo, |k| !existing.contains(k), |key| {
                let (path, name) = key.split_once('|').unwrap_or(("", ""));
                ps(&format!("Enable-ScheduledTask -TaskPath '{}' -TaskName '{}' | Out-Null", path.replace('\'', "''"), name.replace('\'', "''"))).map(|_| ())
            });
            b.tasks = keep;
            b.tasks.extend(todo);
            r?;
        }
        Kind::TrimOn => {
            if let Some(old) = b.trim_old.take() {
                if old != 0 {
                    fsutil_trim(old)?;
                }
            }
        }
        Kind::AnimationsOff => {
            let (a, w) = b.animations.take().unwrap_or((true, true));
            set_animations(a, w)?;
        }
        Kind::HandwritingOff => {
            let caps = b.handwriting_caps.take().unwrap_or_default();
            for c in &caps {
                let o = crate::run::ps(&format!("Add-WindowsCapability -Online -Name '{}' | Out-Null", c.replace('\'', "''")), 900)?;
                if !o.ok {
                    b.handwriting_caps = Some(caps.clone());
                    return Err(format!("Windows Update couldn't reinstall {c} (are you online?)"));
                }
            }
        }
        Kind::HibernateOff
            if b.hibernate_was_on.take().unwrap_or(true) => {
                powercfg(&["/hibernate", "on"])?;
            }
        _ => {}
    }
    Ok(())
}

pub fn revert(t: &Tweak, b: &mut Backup, finals: &Option<PathBuf>) -> Result<(), String> {
    if is_queued(t, b) {
        b.net_queue.retain(|x| x != t.id);
        b.save();
        if b.net_queue.is_empty() {
            unschedule_net_task();
        }
        if !b.has(t.id) {
            return Ok(());
        }
    }
    cache_clear();
    let before = b.clone();
    let r = revert_inner(t, b, finals);
    if r.is_ok() {
        b.clear_refused(t.id);
        b.save();
    }
    if r.is_err() {
        // keep what was restored so far for the list-type backups, and put every other
        // original value back into the backup, so a failed switch-back never forgets anything
        let partial = std::mem::replace(b, before);
        b.net_powersave = partial.net_powersave;
        b.eee = partial.eee;
        b.intmod = partial.intmod;
        b.checksum = partial.checksum;
        b.wifi_roam = partial.wifi_roam;
        b.wifi_mimo = partial.wifi_mimo;
        b.wifi_band = partial.wifi_band;
        b.flow_ctl = partial.flow_ctl;
        b.lso = partial.lso;
        b.coalescing = partial.coalescing;
        b.rss_queues = partial.rss_queues;
        b.steam_overlay = partial.steam_overlay;
        b.nic_buffers = partial.nic_buffers;
        b.rss = partial.rss;
        b.tasks = partial.tasks;
        b.defender_added = partial.defender_added;
        b.defender_proc_added = partial.defender_proc_added;
        b.refused = partial.refused;
        b.save();
    }
    cache_clear();
    r
}

fn revert_inner(t: &Tweak, b: &mut Backup, finals: &Option<PathBuf>) -> Result<(), String> {
    match &t.kind {
        Kind::Reg(sets) => {
            for r in sets {
                let k = reg_key(t.id, r);
                let v = b.reg.get(&k).cloned().unwrap_or_else(|| r.default_off.clone());
                reg::write(r.root, r.path, r.name, &v)?;
                b.reg.remove(&k);
            }
        }
        Kind::DxGlobal { key, off, .. } => {
            match b.dx.get(t.id) {
                Some(old) => dx_set(key, old.as_deref())?,
                None => dx_set(key, Some(off))?,
            }
            b.dx.remove(t.id);
        }
        Kind::SteamOverlayFinals => {
            use crate::steam;
            if steam::steam_running() {
                return Err("close Steam completely first (right-click its tray icon > Exit): Steam saves this setting when it exits and would undo the change".into());
            }
            restore_list(
                &mut b.steam_overlay,
                |(p, _)| !std::path::Path::new(p).exists(),
                |(p, old)| {
                    let f = std::path::Path::new(p);
                    let text = std::fs::read_to_string(f).map_err(|e| format!("couldn't read {p}: {e}"))?;
                    let new = steam::set(&text, &steam::app_path(), steam::OVERLAY_KEY, if old.is_empty() { None } else { Some(old.as_str()) }).ok_or("Steam's settings file doesn't look as expected")?;
                    steam::write(f, &new)
                },
            )?;
        }
        Kind::CompatClean => {
            for (key, old) in std::mem::take(&mut b.compat) {
                if let Some((r, name)) = key.split_once('|') {
                    let root = if r == "HKLM" { Root::HKLM } else { Root::HKCU };
                    reg::write(root, COMPAT_KEY, name, &old)?;
                }
            }
        }
        Kind::GpuPrefFinals => {
            if let Some((p, old)) = b.gpu.take() {
                reg::write(Root::HKCU, DX_KEY, &p, &old)?;
            }
            let saved = std::mem::take(&mut b.gpu_multi);
            for (p, old) in &saved {
                reg::write(Root::HKCU, DX_KEY, p, old)?;
            }
            if saved.is_empty() {
                if let Some(f) = finals {
                    for p in finals_exes_in(f) {
                        reg::write(Root::HKCU, DX_KEY, &p, &Val::Missing)?;
                    }
                }
            }
        }
        Kind::PowerSetting { .. } | Kind::PowerMulti(_) | Kind::PowerModeBest | Kind::AccessKeys | Kind::HibernateOff | Kind::AnimationsOff | Kind::NetPowerSaveOff | Kind::EeeOff | Kind::TrimOn | Kind::ServiceOff(_) | Kind::TasksOff(_) | Kind::DefenderLight | Kind::RssOn | Kind::LastAccessOff | Kind::TcpAutotune | Kind::WifiRoamLow | Kind::WifiMimoNoSmps | Kind::WifiFastBand | Kind::QosFinals | Kind::ChecksumOn | Kind::IntModOff | Kind::VisualFx | Kind::VisualMin | Kind::BlackDesktop | Kind::DevicePowerOff | Kind::NicBuffersMax | Kind::HandwritingOff | Kind::ServicesOff { .. } | Kind::WinFeaturesOff { .. } | Kind::BitLockerOff | Kind::ReservedStorageOff | Kind::MmAgentOff(_) | Kind::FlowControlOff | Kind::UroOff | Kind::RssBaseCpu(_) | Kind::RscOff | Kind::LsoOff | Kind::PacketCoalescingOff | Kind::RssQueuesMax => revert_extra(t, b)?,
        Kind::DefenderProcess => {
            restore_list(&mut b.defender_proc_added, |_| false, |p| ps(&format!("Remove-MpPreference -ExclusionProcess '{}'", p.replace('\'', "''"))).map(|_| ()))?;
        }
        Kind::DefenderExclusion => {
            restore_list(&mut b.defender_added, |_| false, |p| ps(&format!("Remove-MpPreference -ExclusionPath '{}'", p.replace('\'', "''"))).map(|_| ()))?;
        }
        Kind::PowerPlan => {
            // back to Balanced if we never saw the old plan
            let prev = b.power_prev.clone().unwrap_or_else(|| BALANCED_PLAN.into());
            powercfg(&["/setactive", &prev])?;
            if let Some(ours) = b.power_ours.take() {
                let _ = powercfg(&["/delete", &ours]);
            }
            b.power_prev = None;
        }
    }
    b.save();
    after_change(t);
    Ok(())
}

/// Some settings need a nudge to take effect without signing out.
fn after_change(t: &Tweak) {
    if t.id == "mouse_accel_off" {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        let num = |n: &str| match reg::read(Root::HKCU, MOUSE, n) {
            Val::Str(s) => s.trim().parse::<i32>().unwrap_or(0),
            _ => 0,
        };
        let mut p = [num("MouseThreshold1"), num("MouseThreshold2"), num("MouseSpeed")];
        unsafe { SystemParametersInfoW(SPI_SETMOUSE, 0, p.as_mut_ptr() as *mut _, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) };
    }
}

// ---------------- THE FINALS requirements (read only) ----------------

pub struct Requirements {
    pub secure_boot: Option<bool>,
    /// switched on in Windows Security (registry)
    pub memory_integrity: bool,
    /// actually running right now, asked from the kernel (None = unknown)
    pub memory_integrity_running: Option<bool>,
    /// driver test-signing mode on (Elytra needs driver signature enforcement)
    pub test_signing: Option<bool>,
    /// kernel debugging on (Elytra needs it off)
    pub kernel_debugger: Option<bool>,
}

pub fn requirements() -> Requirements {
    let sb = match reg::read(Root::HKLM, r"SYSTEM\CurrentControlSet\Control\SecureBoot\State", "UEFISecureBootEnabled") {
        Val::Dword(v) => Some(v == 1),
        _ => None, // legacy BIOS / unsupported
    };
    let hvci_reg = reg::read(Root::HKLM, r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity", "Enabled") == Val::Dword(1);
    let ci = crate::checks::code_integrity();
    Requirements {
        secure_boot: sb,
        memory_integrity: hvci_reg,
        memory_integrity_running: ci.as_ref().map(|c| c.hvci),
        test_signing: ci.as_ref().map(|c| c.test_signing),
        kernel_debugger: crate::checks::kernel_debugger_on(),
    }
}

// ---------------- restore point ----------------

const SR_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore";

/// `no_limit`: Windows normally makes at most one restore point per 24 hours
/// (SystemRestorePointCreationFrequency, minutes; 0 = no limit, Microsoft Learn "CreateRestorePoint").
/// For "before every change" that limit is set to 0 for this one point and your value is put back right after.
pub fn create_restore_point(no_limit: bool) -> Result<String, String> {
    let old = if no_limit { Some(reg::read(Root::HKLM, SR_KEY, "SystemRestorePointCreationFrequency")) } else { None };
    if old.is_some() {
        let _ = reg::write(Root::HKLM, SR_KEY, "SystemRestorePointCreationFrequency", &Val::Dword(0));
    }
    let r = create_restore_point_inner();
    if let Some(v) = old {
        let _ = reg::write(Root::HKLM, SR_KEY, "SystemRestorePointCreationFrequency", &v);
    }
    r
}

fn create_restore_point_inner() -> Result<String, String> {
    let o = crate::run::ps(
        "Enable-ComputerRestore -Drive \"$env:SystemDrive\\\" -ErrorAction SilentlyContinue; Checkpoint-Computer -Description 'Floppa Boost' -RestorePointType MODIFY_SETTINGS -WarningVariable w 3>$null; if ($w) { 'WARN: ' + $w }",
        240,
    )?;
    let so = o.stdout.trim().to_string();
    if !o.ok || !o.stderr.is_empty() {
        return Err(if o.stderr.is_empty() { "Windows could not create a restore point".into() } else { o.stderr.lines().next().unwrap_or("").to_string() });
    }
    if so.starts_with("WARN") {
        // Windows allows only one restore point per 24 h by default
        Ok("Windows skipped it: a restore point was already made in the last 24 hours, so that one still protects you.".into())
    } else {
        Ok("Restore point created.".into())
    }
}


// ---------------- change history ----------------

fn now_stamp() -> String {
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    let mut st = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut st) };
    format!("{:04}-{:02}-{:02} {:02}:{:02}", st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute)
}

/// appends one line to %APPDATA%\FloppaBoost\history.log
pub fn log_change(line: &str) {
    use std::io::Write;
    if let Ok(mut g) = HISTORY.lock() {
        *g = None;
    }
    let _ = std::fs::create_dir_all(data_dir());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(data_dir().join("history.log")) {
        let _ = writeln!(f, "{}  {}", now_stamp(), line);
    }
}

/// newest first
static HISTORY: std::sync::Mutex<Option<(std::time::Instant, String)>> = std::sync::Mutex::new(None);

/// last n lines of history.log; the file is read again only after a change or every 10 s
/// (the Overview draws this every frame)
pub fn history(n: usize) -> Vec<String> {
    let mut g = match HISTORY.lock() {
        Ok(g) => g,
        Err(e) => e.into_inner(),
    };
    if g.as_ref().is_none_or(|(t, _)| t.elapsed() > std::time::Duration::from_secs(10)) {
        *g = Some((std::time::Instant::now(), std::fs::read_to_string(data_dir().join("history.log")).unwrap_or_default()));
    }
    g.as_ref().map(|(_, t)| t.lines().rev().take(n).map(|l| l.to_string()).collect()).unwrap_or_default()
}

/// true if Floppa Boost already made a restore point today
pub fn restore_point_today() -> bool {
    std::fs::read_to_string(data_dir().join("last_restore_point.txt")).map(|d| d.trim() == today()).unwrap_or(false)
}

pub fn mark_restore_point() {
    let _ = std::fs::create_dir_all(data_dir());
    let _ = std::fs::write(data_dir().join("last_restore_point.txt"), today());
}

/// Boosts that change how Windows works beyond speed (something stops working or looks different).
/// "Turn on all" lists them and can leave them out. BitLocker is never part of "Turn on all".
pub fn trade_off(id: &str) -> Option<&'static str> {
    Some(match id {
        "spooler_off" => "printing stops",
        "xbox_save_tasks_off" => "Xbox and Game Pass games sync cloud saves only while the game runs",
        "family_safety_tasks_off" => "Microsoft Family Safety limits and reports stop on this PC",
        "wifi_fast_band" => "5 and 6 GHz Wi-Fi reach less far through walls",
        "wifi_mimo_no_smps" => "a laptop's Wi-Fi uses a little more battery",
        "steam_overlay_finals" => "no Steam overlay in THE FINALS: no Shift+Tab, no Multibucks purchases, no Steam screenshots or recording",
        "diag_service_off" => "Windows troubleshooters and Task Manager's App history stop",
        "gpu_energy_off" => "Task Manager shows no GPU power usage",
        "smart_dns_off" => "with several connections, a lookup can take a moment longer if the first network doesn't answer",
        "lanman_server_off" => "other PCs can't open shared folders or printers on this PC",
        "ip_helper_off" => "IPv6 transition technologies (Teredo) stop; some Xbox party chat setups need them",
        "connected_devices_off" => "Phone Link, Nearby sharing and some Bluetooth features stop",
        "search_indexing_off" => "Start and File Explorer search get slower",
        "sysmain_off" => "apps start a bit slower",
        "hibernate_off" => "no hibernation and no Fast Startup",
        "background_apps_off" => "Store apps don't update or notify in the background",
        "store_autoupdate_off" => "Store apps don't update by themselves",
        "location_off" => "apps can't use your location",
        "mail_sync_off" => "the Mail and Calendar apps stop syncing in the background",
        "autoplay_service_off" => "no AutoPlay pop-up for USB sticks and discs",
        "handwriting_off" => "pen handwriting input is removed",
        "wmic_off" => "old scripts and some installers that use WMIC stop working",
        "vbscript_off" => "old .vbs scripts and some old installers stop working",
        "openssh_client_off" => "the ssh command is removed (git with ssh keys)",
        "old_tools_off" => "Internet Explorer mode, Steps Recorder, PowerShell ISE and face sign-in are removed",
        "printing_extras_off" => "XPS printing and internet printing are removed",
        "fax_scan_off" => "the Fax and Scan app is removed",
        "math_input_off" => "the Math Input Panel is removed",
        "wmp_legacy_off" => "the old Windows Media Player is removed",
        "network_extras_off" => "SMB Direct, Remote Differential Compression and Work Folders are removed",
        "recall_feature_off" => "Recall is removed",
        "black_desktop" => "your wallpaper becomes plain black",
        "visual_min" => "font smoothing, shadows and icon previews are off",
        "visual_fx_performance" => "Windows looks plainer (no animations, shadows, fades)",
        "animations_off" => "window animations are off",
        "transparency_off" => "no transparency effects",
        "defender_process" => "Defender no longer scans what THE FINALS' processes do",
        "keep_gpu_driver" => "Windows Update no longer installs graphics drivers",
        "intmod_off" => "the network card raises more CPU interrupts",
        "svchost_grouping" => "a crashing service can take others in its group with it",
        "reserved_storage_off" => "Windows updates need enough free space on their own",
        "browser_ai_model_off" => "Chrome and Edge show \"managed by your organization\"",
        "short_names_off" => "very old programs that need 8.3 short file names can fail on new files",
        "power_throttling_off" => "laptops use more battery",
        "prefer_ipv4" => "Windows tries IPv4 first for every connection",
        _ => return None,
    })
}
