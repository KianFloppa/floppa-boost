//! THE FINALS settings: edits only the game's own menu settings file (GameUserSettings.ini), only
//! while the game is closed. Never Engine.ini, never the running game. A backup is written before
//! every save, and "My comp settings" keeps the owner's own values to put back after a patch reset.

use std::path::PathBuf;

pub enum Kind {
    /// 0 Low .. 3 Epic (the game's quality steps)
    Level,
    Bool,
    /// typed number between min and max; `float` = written like the game does ("165.000000")
    Number { min: f64, max: f64, float: bool },
    /// 0 Fullscreen, 1 Borderless Fullscreen, 2 Windowed
    Window,
}

pub struct Def {
    pub section: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub kind: Kind,
    /// other keys the game keeps equal to this one
    pub also: &'static [&'static str],
}

const SG: &str = "ScalabilityGroups";
const EM: &str = "/Script/EmbarkUserSettings.EmbarkGameUserSettings";

pub fn defs() -> Vec<Def> {
    let lvl = |key, label| Def { section: SG, key, label, group: "Quality", kind: Kind::Level, also: &[] };
    vec![
        Def { section: EM, key: "FullscreenMode", label: "Window Mode", group: "Display", kind: Kind::Window, also: &["LastConfirmedFullscreenMode", "PreferredFullscreenMode"] },
        Def { section: EM, key: "ResolutionSizeX", label: "Display width", group: "Display", kind: Kind::Number { min: 640.0, max: 7680.0, float: false }, also: &["LastUserConfirmedResolutionSizeX"] },
        Def { section: EM, key: "ResolutionSizeY", label: "Display height", group: "Display", kind: Kind::Number { min: 360.0, max: 4320.0, float: false }, also: &["LastUserConfirmedResolutionSizeY"] },
        Def { section: EM, key: "bUseVSync", label: "VSync", group: "Display", kind: Kind::Bool, also: &[] },
        Def { section: EM, key: "bAntiLag2Enabled", label: "AMD Anti-Lag 2", group: "Display", kind: Kind::Bool, also: &[] },
        Def { section: EM, key: "FrameRateLimit", label: "Frame Rate Limit (0 = no limit)", group: "Display", kind: Kind::Number { min: 0.0, max: 1000.0, float: true }, also: &[] },
        Def { section: SG, key: "sg.ResolutionQuality", label: "Upscaled Resolution (%)", group: "Resolution scaling", kind: Kind::Number { min: 25.0, max: 100.0, float: false }, also: &[] },
        lvl("sg.ViewDistanceQuality", "View Distance"),
        lvl("sg.AntiAliasingQuality", "Anti-Aliasing"),
        lvl("sg.ShadowQuality", "Shadows"),
        lvl("sg.PostProcessQuality", "Post-Processing"),
        lvl("sg.TextureQuality", "Texture"),
        lvl("sg.EffectsQuality", "Effects"),
        lvl("sg.ReflectionQuality", "Reflections"),
        lvl("sg.FoliageQuality", "Foliage"),
        lvl("sg.GlobalIlluminationQuality", "Global Illumination"),
        lvl("sg.ShadingQuality", "Shading (hidden, not in the game's menu)"),
        lvl("sg.LandscapeQuality", "Landscape (hidden, not in the game's menu)"),
        Def { section: EM, key: "LensDistortionEnabled", label: "Lens distortion", group: "Quality", kind: Kind::Bool, also: &[] },
        Def { section: EM, key: "MotionBlurScale", label: "Motion blur strength (%)", group: "Quality", kind: Kind::Number { min: 0.0, max: 100.0, float: true }, also: &[] },
        Def { section: "/script/engine.inputsettings", key: "bEnableMouseSmoothing", label: "Mouse smoothing", group: "Input", kind: Kind::Bool, also: &[] },
        Def { section: "/script/engine.inputsettings", key: "bViewAccelerationEnabled", label: "View acceleration (hidden)", group: "Input", kind: Kind::Bool, also: &[] },
        Def { section: "/script/engine.inputsettings", key: "bRawInputEnabled", label: "Raw mouse input (hidden, community report)", group: "Input", kind: Kind::Bool, also: &[] },
        Def { section: EM, key: "bIdleEnergySavingEnabled", label: "Idle Energy Saving", group: "Energy saving", kind: Kind::Bool, also: &[] },
        Def { section: EM, key: "bInactiveWindowEnergySavingEnabled", label: "Inactive Window Energy Saving", group: "Energy saving", kind: Kind::Bool, also: &[] },
    ]
}

pub fn path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default().join(r"Discovery\Saved\Config\WindowsClient\GameUserSettings.ini")
}

fn data_dir() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default().join("FloppaBoost")
}

pub fn comp_path() -> PathBuf {
    data_dir().join("finals_comp_settings.ini")
}

/// The file as lines, so everything we don't know stays exactly as it was.
#[derive(Clone, Default)]
pub struct Ini {
    pub lines: Vec<String>,
}

impl Ini {
    pub fn parse(text: &str) -> Ini {
        Ini { lines: text.lines().map(|l| l.to_string()).collect() }
    }
    pub fn load(p: &std::path::Path) -> Option<Ini> {
        std::fs::read_to_string(p).ok().map(|t| Ini::parse(t.trim_start_matches('\u{feff}')))
    }
    fn section_range(&self, section: &str) -> Option<(usize, usize)> {
        let head = format!("[{}]", section.to_lowercase());
        let start = self.lines.iter().position(|l| l.trim().to_lowercase() == head)?;
        let end = self.lines[start + 1..].iter().position(|l| l.trim().starts_with('[')).map_or(self.lines.len(), |e| start + 1 + e);
        Some((start, end))
    }
    pub fn get(&self, section: &str, key: &str) -> Option<String> {
        let (s, e) = self.section_range(section)?;
        self.lines[s + 1..e].iter().find_map(|l| {
            let (k, v) = l.split_once('=')?;
            (k.trim().eq_ignore_ascii_case(key)).then(|| v.trim().to_string())
        })
    }
    pub fn set(&mut self, section: &str, key: &str, val: &str) {
        let line = format!("{key}={val}");
        match self.section_range(section) {
            Some((s, e)) => {
                if let Some(i) = (s + 1..e).find(|&i| self.lines[i].split_once('=').is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(key))) {
                    self.lines[i] = line;
                } else {
                    // after the last non-empty line of the section
                    let mut at = e;
                    while at > s + 1 && self.lines[at - 1].trim().is_empty() {
                        at -= 1;
                    }
                    self.lines.insert(at, line);
                }
            }
            None => {
                self.lines.push(String::new());
                self.lines.push(format!("[{section}]"));
                self.lines.push(line);
            }
        }
    }
    pub fn text(&self) -> String {
        let mut t = self.lines.join("\r\n");
        t.push_str("\r\n");
        t
    }
}

/// value in the form the game writes
pub fn format(d: &Def, v: f64) -> String {
    match d.kind {
        Kind::Number { float: true, .. } => format!("{v:.6}"),
        Kind::Bool => if v != 0.0 { "True".into() } else { "False".into() },
        _ => format!("{}", v.round() as i64),
    }
}

pub fn value(d: &Def, raw: &str) -> Option<f64> {
    match d.kind {
        Kind::Bool => Some(if raw.eq_ignore_ascii_case("true") { 1.0 } else { 0.0 }),
        _ => raw.parse().ok(),
    }
}

/// (label, old value, new value) for every known setting that differs
pub fn diff(cur: &Ini, want: &Ini) -> Vec<(&'static str, String, String)> {
    defs()
        .into_iter()
        .filter_map(|d| {
            let w = want.get(d.section, d.key)?;
            let c = cur.get(d.section, d.key).unwrap_or_default();
            (c != w).then_some((d.label, c, w))
        })
        .collect()
}

/// copies only the known settings from `from` into `into` (keeps the game's own version and cache lines)
pub fn merge(into: &mut Ini, from: &Ini) {
    for d in defs() {
        if let Some(v) = from.get(d.section, d.key) {
            into.set(d.section, d.key, &v);
            for a in d.also {
                into.set(d.section, a, &v);
            }
        }
    }
}

/// (exists, minutes since the last change, read-only) of the settings file
pub fn file_info() -> (bool, Option<u64>, bool) {
    match std::fs::metadata(path()) {
        Ok(m) => (true, m.modified().ok().and_then(|t| t.elapsed().ok()).map(|d| d.as_secs() / 60), m.permissions().readonly()),
        Err(_) => (false, None, false),
    }
}

pub fn is_locked() -> bool {
    std::fs::metadata(path()).is_ok_and(|m| m.permissions().readonly())
}

/// read-only on/off: locked, the game can't overwrite the file when it closes (and can't save
/// changes made in its own menu either)
pub fn set_locked(on: bool) -> Result<(), String> {
    let p = path();
    let mut perm = std::fs::metadata(&p).map_err(|e| e.to_string())?.permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perm.set_readonly(on);
    std::fs::set_permissions(&p, perm).map_err(|e| e.to_string())
}

/// Writes the settings file, backs up the current file first (the very first one is kept forever,
/// plus the last 10). Returns true when the game was running: then the file is locked (read-only)
/// so the game can't overwrite it when it closes, and the values apply on its next start. The
/// running game is never touched; it only reads this file when it starts.
pub fn save(ini: &Ini) -> Result<bool, String> {
    let running = crate::checks::finals_running();
    let p = path();
    let dir = data_dir().join("finals_settings_backup");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    if p.exists() {
        let first = dir.join("GameUserSettings-original.ini");
        if !first.exists() {
            std::fs::copy(&p, &first).map_err(|e| format!("backup failed: {e}"))?;
        }
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        std::fs::copy(&p, dir.join(format!("GameUserSettings-{stamp}.ini"))).map_err(|e| format!("backup failed: {e}"))?;
        let mut old: Vec<PathBuf> = std::fs::read_dir(&dir).map(|r| r.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().chars().nth(17).is_some_and(|c| c.is_ascii_digit()))).collect()).unwrap_or_default();
        old.sort();
        while old.len() > 10 {
            let _ = std::fs::remove_file(old.remove(0));
        }
    }
    let was_locked = is_locked();
    if was_locked {
        set_locked(false)?;
    }
    let r = std::fs::write(&p, ini.text()).map_err(|e| e.to_string());
    if was_locked || running {
        set_locked(true)?;
    }
    if running {
        // locked only for this game session: unlocked again once the game is closed (see auto_unlock)
        let _ = std::fs::write(data_dir().join("finals_lock_until_closed"), "1");
    }
    r.map(|_| running)
}

/// A lock that saving during a match set is only meant to stop the game from overwriting the
/// values when that session ends. Once the game is closed it is removed again, so the game can
/// save changes made in its own menu next time. Returns true when it unlocked.
pub fn auto_unlock() -> bool {
    let flag = data_dir().join("finals_lock_until_closed");
    if !flag.exists() || crate::checks::finals_running() {
        return false;
    }
    let _ = std::fs::remove_file(&flag);
    is_locked() && set_locked(false).is_ok()
}

/// the user switched the lock himself: no automatic unlock
pub fn clear_auto_unlock() {
    let _ = std::fs::remove_file(data_dir().join("finals_lock_until_closed"));
}

/// the newest backup, for "Undo last save"
pub fn last_backup() -> Option<PathBuf> {
    let dir = data_dir().join("finals_settings_backup");
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).filter(|p| !p.to_string_lossy().ends_with("original.ini")).collect();
    v.sort();
    v.pop()
}

/// marks a comp file the owner saved himself with the button
const MINE: &str = "; FloppaBoost: saved with the button";

pub fn save_comp(ini: &Ini) -> Result<(), String> {
    std::fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
    let mut i = ini.clone();
    i.lines.retain(|l| l != MINE);
    i.lines.insert(0, MINE.to_string());
    std::fs::write(comp_path(), i.text()).map_err(|e| e.to_string())
}

/// The owner's comp settings (his own menu values, 2026-12-12), the default to put back.
/// Two changes on top, both no visual loss for play: motion blur strength 0 (motion blur is off
/// anyway) and the hidden landscape quality Low instead of Epic.
const BUILT_IN: &str = "[ScalabilityGroups]
sg.ResolutionQuality=100
sg.ViewDistanceQuality=0
sg.AntiAliasingQuality=0
sg.ShadowQuality=0
sg.GlobalIlluminationQuality=0
sg.ReflectionQuality=0
sg.PostProcessQuality=0
sg.TextureQuality=0
sg.EffectsQuality=0
sg.FoliageQuality=0
sg.ShadingQuality=0
sg.LandscapeQuality=0

[/Script/EmbarkUserSettings.EmbarkGameUserSettings]
bAntiLag2Enabled=True
MotionBlurScale=0.000000
LensDistortionEnabled=False
bUseVSync=False
ResolutionSizeX=2560
ResolutionSizeY=1440
FullscreenMode=1
FrameRateLimit=165.000000
bIdleEnergySavingEnabled=True
bInactiveWindowEnergySavingEnabled=True

[/script/engine.inputsettings]
bEnableMouseSmoothing=False
bViewAccelerationEnabled=False
bRawInputEnabled=True";

/// your saved comp settings if you saved them with the button, else the built-in ones
pub fn comp() -> Ini {
    match Ini::load(&comp_path()) {
        Some(i) if i.lines.first().is_some_and(|l| l == MINE) => i,
        _ => Ini::parse(BUILT_IN),
    }
}
