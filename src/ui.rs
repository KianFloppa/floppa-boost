use crate::startup::{self, StartupApp};
use crate::checks;
use crate::tweaks::{self, Backup, FirstScan, Impact, Origin, Status, Tweak};
use eframe::egui::{self, Color32, RichText};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// calm system-utility palette (0.86.0): one blue accent, muted status colours, neutral headings
/// "good / done / on" states
const ACCENT: Color32 = Color32::from_rgb(70, 180, 125);
const RED: Color32 = Color32::from_rgb(229, 96, 88);
const AMBER: Color32 = Color32::from_rgb(222, 170, 72);
/// information, sizes, links
const BLUE: Color32 = Color32::from_rgb(120, 168, 250);
/// section and page headings
const HEAD: Color32 = Color32::from_rgb(236, 238, 242);
/// primary buttons, selection, focus
const PRIMARY: Color32 = Color32::from_rgb(56, 116, 230);
const BG: Color32 = Color32::from_rgb(24, 26, 31);
const PANEL: Color32 = Color32::from_rgb(30, 33, 39);
const CARD: Color32 = Color32::from_rgb(36, 39, 46);
const LINE: Color32 = Color32::from_rgb(52, 56, 65);

/// the app's look: dark neutral greys, rounded cards, one blue accent, readable type
fn theme(ctx: &egui::Context) {
    use egui::{FontFamily, FontId, TextStyle};
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = Color32::from_rgb(20, 22, 26);
    v.faint_bg_color = CARD;
    v.window_stroke = egui::Stroke::new(1.0, LINE);
    v.window_corner_radius = 10.0.into();
    v.menu_corner_radius = 8.0.into();
    v.selection.bg_fill = PRIMARY;
    v.selection.stroke = egui::Stroke::new(1.0, Color32::WHITE);
    v.hyperlink_color = BLUE;
    v.override_text_color = Some(Color32::from_rgb(214, 218, 225));
    let r: egui::CornerRadius = 7.0.into();
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.weak_bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, LINE);
    v.widgets.noninteractive.corner_radius = 10.0.into();
    v.widgets.inactive.bg_fill = Color32::from_rgb(46, 50, 59);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(46, 50, 59);
    v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
    v.widgets.inactive.corner_radius = r;
    v.widgets.hovered.bg_fill = Color32::from_rgb(58, 63, 74);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(58, 63, 74);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(80, 86, 98));
    v.widgets.hovered.corner_radius = r;
    v.widgets.active.bg_fill = Color32::from_rgb(66, 72, 84);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(66, 72, 84);
    v.widgets.active.corner_radius = r;
    v.widgets.open.corner_radius = r;
    ctx.set_visuals(v);
    let mut st = (*ctx.global_style()).clone();
    st.spacing.item_spacing = egui::vec2(8.0, 7.0);
    st.spacing.button_padding = egui::vec2(12.0, 5.0);
    st.spacing.interact_size.y = 30.0;
    st.text_styles = [
        (TextStyle::Heading, FontId::new(24.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(13.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
    ]
    .into();
    ctx.set_global_style(st);
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Overview,
    Boost,
    Clean,
    FinalsInfo,
    Finals,
    Startup,
}

pub struct App {
    tab: Tab,
    tweaks: Vec<Tweak>,
    state: Vec<Status>,
    backup: Backup,
    finals: Option<std::path::PathBuf>,
    finals_input: String,
    req: tweaks::Requirements,
    startup: Vec<StartupApp>,
    /// Startup tab, services section: None = not loaded yet
    bg_services: Option<Vec<startup::BgService>>,
    bg_tasks: Vec<startup::BgTask>,
    bg_rx: Inbox<(Vec<startup::BgService>, Vec<startup::BgTask>)>,
    bg_loading: bool,
    /// Startup tab, preinstalled apps: None = not read yet
    apps: Option<Vec<crate::apps::Installed>>,
    app_confirm: Option<&'static str>,
    app_busy: Option<&'static str>,
    app_rx: Inbox<(&'static str, Result<(), String>)>,
    /// last Windows-feature answer the boosts were checked against
    win_gen: u64,
    /// what still needs a restart (kept across app starts)
    restart_state: tweaks::RestartState,
    /// switched on, but still not active after a real restart (tweak ids or "memory_integrity")
    stuck: Vec<String>,
    fast_startup: bool,
    /// last error per boost, shown on its row until it works
    errors: std::collections::HashMap<&'static str, String>,
    status: Option<(String, bool, Instant)>,
    restore: Arc<Mutex<Option<Result<String, String>>>>,
    restore_busy: bool,
    admin: bool,
    first: FirstScan,
    win: tweaks::WindowsInfo,
    scanned_at: Instant,
    slow: Arc<Mutex<Option<checks::Slow>>>,
    slow_result: Option<checks::Slow>,
    slow_busy: bool,
    refresh_rate: Option<checks::Refresh>,
    /// refresh-rate trial: (started, old Hz, new Hz); goes back to the old rate unless confirmed within 15 s
    refresh_try: Option<(Instant, u32, u32)>,
    monitor_igpu: Option<(String, String)>,
    game_compressed: (usize, usize),
    /// game folder decompression: None = idle, Some(None) = running, Some(Some(result)) = finished
    decompress_job: Job<Result<(), String>>,
    /// shader cache reset: None = idle, Some(None) = running, Some(Some(result)) = finished
    shader_job: Job<Result<(u64, u64), String>>,
    drivers: Vec<checks::Driver>,
    disks: Vec<checks::Disk>,
    pagefile_on: bool,
    clean_cats: Vec<crate::clean::Cat>,
    clean_sel: Vec<bool>,
    clean_scan: Arc<Mutex<Option<Vec<crate::clean::Scan>>>>,
    clean_sizes: Option<Vec<crate::clean::Scan>>,
    clean_scanning: bool,
    clean_job: Arc<Mutex<CleanJob>>,
    clean_confirm: bool,
    upd: Arc<Mutex<crate::update::State>>,
    /// set while a cleanup or restore point runs: the updater waits before restarting
    busy: Arc<std::sync::atomic::AtomicBool>,
    /// "Check for updates" pressed
    check_now: Arc<std::sync::atomic::AtomicBool>,
    after_update: bool,
    /// the version whose "Install" button was pressed (automatic updates off)
    install: Arc<Mutex<Option<String>>>,
    /// background status check
    state_rx: Arc<Mutex<Option<Vec<Status>>>>,
    checking: bool,
    first_done: bool,
    /// background "Apply recommended" / "Turn on all"
    batch: Arc<Mutex<Batch>>,
    settings: tweaks::Settings,
    /// Boost tab filters
    filter_text: String,
    filter_cat: Option<tweaks::Category>,
    filter_show: Show,
    filter_rec: bool,
    /// "Turn on all" confirmation open
    confirm_all: bool,
    /// the running batch re-applies boosts that are already on
    reapplying: bool,
    /// the running batch switches boosts off (single switch, Revert everything)
    reverting: bool,
    /// "What didn't work" window: title and (boost, reason) for every problem
    report: Option<(String, Vec<(String, String)>)>,
    /// THE FINALS settings file: as on disk, the edited copy, my comp settings; loaded once
    gs_disk: Option<crate::finals_settings::Ini>,
    gs_edit: Option<crate::finals_settings::Ini>,
    gs_comp: Option<crate::finals_settings::Ini>,
    gs_loaded: bool,
    /// boosts whose full description is open
    expanded: std::collections::HashSet<&'static str>,
    /// THE FINALS crash reports, read when Game info is first opened
    crashes: Option<Vec<crate::crashes::Crash>>,
    crashes_all: bool,
    gs_confirm_comp: bool,
    /// file state read when loading or saving, not every frame: (exists, minutes since change, read-only), newest backup
    gs_info: (bool, Option<u64>, bool),
    gs_backup: Option<std::path::PathBuf>,
    /// automatic update checks on (shared with the updater thread)
    auto_update: Arc<std::sync::atomic::AtomicBool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Show {
    All,
    NotOn,
    On,
    NotAvailable,
}

impl Show {
    fn label(self) -> &'static str {
        match self {
            Show::All => "Everything",
            Show::NotOn => "Not on yet",
            Show::On => "On",
            Show::NotAvailable => "Not available here",
        }
    }
}

const CATS: [tweaks::Category; 9] = [
    tweaks::Category::Finals,
    tweaks::Category::Gaming,
    tweaks::Category::Power,
    tweaks::Category::Input,
    tweaks::Category::Network,
    tweaks::Category::Storage,
    tweaks::Category::Privacy,
    tweaks::Category::Features,
    tweaks::Category::Visual,
];

/// what a finished batch hands back: new backup, (boost name, error or empty), ids that need a restart
type BatchDone = (Backup, Vec<(String, String)>, Vec<String>);
/// a background job slot: None = idle, Some(None) = running, Some(Some(result)) = finished
type Job<T> = Arc<Mutex<Option<Option<T>>>>;
/// a one-shot answer from a worker thread
type Inbox<T> = Arc<Mutex<Option<T>>>;

#[derive(Default)]
struct Batch {
    running: bool,
    progress: String,
    /// finished: new backup + (tweak name, error or empty) + ids of applied boosts that need a restart
    done: Option<BatchDone>,
}

#[derive(Default)]
struct CleanJob {
    running: bool,
    current: String,
    /// (name, freed, skipped, note)
    results: Vec<(String, u64, u64, String)>,
    finished: bool,
    /// free space on the Windows drive in GB: before the clean, and after it
    free_before: f64,
    free_after: Option<f64>,
    /// how many items this clean has
    total: usize,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme(&cc.egui_ctx);
        let finals = tweaks::find_finals();
        let mut app = Self {
            tab: Tab::Overview,
            tweaks: tweaks::all(),
            state: vec![],
            backup: Backup::load(),
            finals_input: finals.as_ref().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
            finals,
            req: tweaks::requirements(),
            startup: startup::list(),
            bg_services: None,
            bg_tasks: Vec::new(),
            bg_rx: Arc::new(Mutex::new(None)),
            bg_loading: false,
            apps: None,
            app_confirm: None,
            app_busy: None,
            app_rx: Arc::new(Mutex::new(None)),
            win_gen: 0,
            restart_state: tweaks::RestartState::load(),
            stuck: Vec::new(),
            fast_startup: tweaks::fast_startup_on(),
            errors: std::collections::HashMap::new(),
            status: None,
            restore: Arc::new(Mutex::new(None)),
            restore_busy: false,
            admin: unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 },
            first: FirstScan::default(),
            win: tweaks::windows_info(),
            scanned_at: Instant::now(),
            slow: Arc::new(Mutex::new(None)),
            slow_result: None,
            slow_busy: false,
            refresh_rate: None,
            refresh_try: None,
            monitor_igpu: None,
            game_compressed: (0, 0),
            decompress_job: Arc::new(Mutex::new(None)),
            shader_job: Arc::new(Mutex::new(None)),
            drivers: vec![],
            disks: vec![],
            pagefile_on: true,
            clean_sel: Vec::new(),
            clean_cats: crate::clean::categories(),
            clean_scan: Arc::new(Mutex::new(None)),
            clean_sizes: None,
            clean_scanning: false,
            clean_job: Arc::new(Mutex::new(CleanJob::default())),
            clean_confirm: false,
            upd: Arc::new(Mutex::new(crate::update::State::Checking)),
            busy: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            check_now: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            after_update: std::env::args().any(|a| a == "--after-update"),
            install: Arc::new(Mutex::new(None)),
            state_rx: Arc::new(Mutex::new(None)),
            checking: false,
            first_done: false,
            batch: Arc::new(Mutex::new(Batch::default())),
            settings: tweaks::Settings::load(),
            filter_text: String::new(),
            filter_cat: None,
            filter_show: Show::All,
            filter_rec: false,
            confirm_all: false,
            reapplying: false,
            reverting: false,
            report: None,
            gs_disk: None,
            gs_edit: None,
            gs_comp: None,
            gs_loaded: false,
            expanded: Default::default(),
            crashes: None,
            crashes_all: false,
            gs_confirm_comp: false,
            gs_info: (false, None, false),
            gs_backup: None,
            auto_update: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        };
        tweaks::LEAVE_DEFENDER.store(app.settings.leave_defender, std::sync::atomic::Ordering::SeqCst);
        tweaks::NET_LATER.store(!app.settings.net_now, std::sync::atomic::Ordering::SeqCst);
        app.clean_sel = app.clean_cats.iter().map(|c| app.settings.clean_sel.get(c.id).copied().unwrap_or(c.default_on)).collect();
        app.state = vec![Status::Off; app.tweaks.len()];
        app.auto_update.store(app.settings.auto_update(), std::sync::atomic::Ordering::SeqCst);
        app.start_update(&cc.egui_ctx);
        app.refresh_async(&cc.egui_ctx);
        app.system_checks(&cc.egui_ctx);
        app
    }

    /// checks every setting right now (short wait), used right after a change
    fn refresh(&mut self) {
        self.state = tweaks::status_all(&self.tweaks, &self.backup, &self.finals);
        self.scanned_at = Instant::now();
        self.update_restart();
    }

    /// Memory Integrity is switched on in Windows Security but not running
    fn mi_waiting(&self) -> bool {
        self.req.memory_integrity && self.req.memory_integrity_running == Some(false)
    }

    /// a definite reason why Memory Integrity can't start, so another restart won't help
    fn mi_blocked(&self) -> Option<&'static str> {
        if !self.mi_waiting() {
            return None;
        }
        if !checks::hypervisor_present() && !checks::virtualization_in_firmware() {
            return Some("virtualization is switched off in the BIOS (AMD: \"SVM Mode\", Intel: \"Intel Virtualization Technology\" / VT-x), and Memory Integrity can't run without it. Floppa Boost never changes BIOS settings: switch it on there yourself.");
        }
        if self.slow_result.as_ref().and_then(|s| s.hv_launch_off) == Some(true) {
            return Some("Windows' hypervisor is switched off in the boot settings (hypervisorlaunchtype Off, often left behind by tweak tools). Run \"bcdedit /set hypervisorlaunchtype auto\" as administrator, then restart.");
        }
        None
    }

    fn mi_note(&self) -> String {
        if let Some(why) = self.mi_blocked() {
            format!("Windows can't start it: {why}")
        } else if self.stuck.iter().any(|k| k == "memory_integrity") {
            "Windows didn't start it after the restart. Usually a driver blocks it: open Core isolation and look at \"Review incompatible drivers\".".into()
        } else {
            "restart your PC (Start > Power > Restart)".into()
        }
    }

    /// recomputes what waits for a restart and what a restart did not fix
    fn update_restart(&mut self) {
        // only with real data: before the first scan (or while Memory Integrity's state is unknown)
        // nothing looks pending, which would wrongly forget what was seen in earlier Windows starts
        if !self.first_done || self.state.len() != self.tweaks.len() || (self.req.memory_integrity && self.req.memory_integrity_running.is_none()) {
            return;
        }
        let mut keys: Vec<String> = (0..self.tweaks.len()).filter(|&i| self.state[i] == Status::Pending).map(|i| self.tweaks[i].id.to_string()).collect();
        if self.mi_waiting() {
            keys.push("memory_integrity".into());
        }
        self.stuck = self.restart_state.update_pending(&keys);
        if self.mi_blocked().is_some() && !self.stuck.iter().any(|k| k == "memory_integrity") {
            self.stuck.push("memory_integrity".into());
        }
        self.fast_startup = tweaks::fast_startup_on();
    }

    fn is_stuck(&self, i: usize) -> bool {
        self.stuck.iter().any(|k| k == self.tweaks[i].id)
    }

    /// names of everything a restart would finish
    fn restart_reasons(&self) -> Vec<String> {
        let changed = self.restart_state.changed_now();
        let mut v: Vec<String> = (0..self.tweaks.len())
            .filter(|&i| (self.state.get(i) == Some(&Status::Pending) && !self.is_stuck(i)) || changed.iter().any(|c| c == self.tweaks[i].id))
            .map(|i| self.tweaks[i].name.to_string())
            .collect();
        if self.mi_waiting() && !self.stuck.iter().any(|k| k == "memory_integrity") {
            v.push("Memory Integrity".into());
        }
        v
    }

    fn stuck_names(&self) -> Vec<String> {
        self.stuck
            .iter()
            .map(|k| if k == "memory_integrity" { "Memory Integrity".to_string() } else { self.tweaks.iter().find(|t| t.id == k).map_or(k.clone(), |t| t.name.to_string()) })
            .collect()
    }

    /// checks every setting in the background, the window stays responsive
    fn refresh_async(&mut self, ctx: &egui::Context) {
        if self.checking {
            return;
        }
        self.checking = true;
        let slot = self.state_rx.clone();
        let b = self.backup.clone();
        let f = self.finals.clone();
        let c = ctx.clone();
        std::thread::spawn(move || {
            let st: Vec<Status> = tweaks::status_all(&tweaks::all(), &b, &f);
            *slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(st);
            c.request_repaint();
        });
    }

    fn busy_ui(&self) -> bool {
        self.checking || self.batch.lock().unwrap_or_else(std::sync::PoisonError::into_inner).running
    }

    fn on(&self, i: usize) -> bool {
        matches!(self.state[i], Status::On | Status::Pending)
    }

    fn origin(&self, i: usize) -> Origin {
        let o = tweaks::origin(&self.tweaks[i], self.state[i], &self.backup);
        // switched on since the last real restart: Windows only uses it after the next one
        if matches!(o, Origin::AlreadyOptimized | Origin::ByBoost) && self.tweaks[i].restart && self.restart_state.changed_now().iter().any(|c| c == self.tweaks[i].id) {
            return Origin::WaitingRestart;
        }
        o
    }

    /// fast checks now, slow ones (PowerShell) in the background
    fn system_checks(&mut self, ctx: &egui::Context) {
        self.refresh_rate = checks::refresh_rate();
        self.monitor_igpu = checks::monitor_on_igpu();
        self.game_compressed = self.finals.as_ref().map(|f| checks::game_files_compressed(f)).unwrap_or((0, 0));
        self.drivers = checks::gpu_drivers();
        self.pagefile_on = checks::pagefile_on();
        let mut letters = vec!['C'];
        if let Some(c) = self.finals.as_ref().and_then(|p| p.to_string_lossy().chars().next()).map(|c| c.to_ascii_uppercase()) {
            if c.is_ascii_alphabetic() && !letters.contains(&c) {
                letters.push(c);
            }
        }
        self.disks = letters
            .iter()
            .filter_map(|&l| {
                checks::disk_space(l).map(|(free, total)| checks::Disk {
                    letter: l,
                    label: if l == 'C' { "Windows drive" } else { "THE FINALS drive" },
                    free_gb: free,
                    total_gb: total,
                    media: String::new(),
                })
            })
            .collect();
        if let Some(d) = self.disks.iter_mut().find(|d| d.letter != 'C') {
            d.label = "THE FINALS drive";
        }
        if self.finals.as_ref().is_some_and(|p| p.to_string_lossy().to_uppercase().starts_with('C')) {
            if let Some(d) = self.disks.first_mut() {
                d.label = "Windows + THE FINALS drive";
            }
        }
        if !self.slow_busy {
            self.slow_busy = true;
            let slot = self.slow.clone();
            let c = ctx.clone();
            std::thread::spawn(move || {
                let r = checks::slow_checks(&letters);
                *slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(r);
                c.request_repaint();
            });
        }
    }


    /// short explanation of where an "already optimized" setting came from
    fn origin_note(&self, i: usize) -> String {
        match self.origin(i) {
            Origin::AlreadyOptimized => {
                if self.first.state.get(self.tweaks[i].id).copied().unwrap_or(false) {
                    format!("Already optimized before Floppa Boost (first scan {})", self.first.date)
                } else {
                    "Already optimized (changed outside Floppa Boost)".into()
                }
            }
            Origin::ByBoost if self.backup.refused_count(self.tweaks[i].id) > 0 => format!(
                "Optimized by Floppa Boost, except {} that Windows or the driver doesn't allow (left as they are)",
                self.backup.refused_count(self.tweaks[i].id)
            ),
            Origin::ByBoost => {
                let id = self.tweaks[i].id;
                if (id == "telemetry_level" || id == "diagtrack_off" || id == "telemetry_traces_off") && tweaks::insider_pc() {
                    "Optimized by Floppa Boost. This PC gets Windows Insider builds, which Microsoft only delivers with optional diagnostic data on: switch this off if you want new Insider builds".into()
                } else {
                    "Optimized by Floppa Boost (your old value is backed up)".into()
                }
            }
            Origin::CanOptimize => "Can be optimized".into(),
            Origin::WaitingRestart if tweaks::is_queued(&self.tweaks[i], &self.backup) => "Waiting: applied by itself right after your next restart and sign-in, so your internet doesn't drop now".into(),
            Origin::WaitingRestart if self.is_stuck(i) => "Windows has it switched on, but your graphics driver did not activate it after the restart. Floppa Boost can't do more here; it becomes active if a later driver supports it.".into(),
            Origin::WaitingRestart => "Switched on, becomes active after your next restart (no need to switch it on again)".into(),
            Origin::NotSupported if self.backup.refused_count(self.tweaks[i].id) > 0 => "Windows or the driver refused every part of it here (the reason is under \"Last try failed\"). \"Try again\" retries once.".into(),
            Origin::NotSupported => tweaks::not_available_reason(&self.tweaks[i])
                .unwrap_or(match self.tweaks[i].category {
                    tweaks::Category::Network => "Not available here: your connected network adapter's driver doesn't offer this setting",
                    tweaks::Category::Power => "Not available here: your power plan or hardware doesn't have this setting",
                    _ => "Not available on this PC (your hardware or driver doesn't support it)",
                })
                .into(),
        }
    }

    /// "Apply recommended" in the background: restore point first (per the restore point setting), then every
    /// recommended tweak that is really off. Each one is re-checked right before it is applied,
    /// so a power plan switch earlier in the run never causes a double change.
    fn optimize_rest(&mut self, ctx: &egui::Context) {
        let ids: Vec<usize> = (0..self.tweaks.len()).filter(|&i| self.tweaks[i].recommended && self.state[i] == Status::Off).collect();
        self.run_batch(ctx, ids);
    }

    fn run_batch(&mut self, ctx: &egui::Context, ids: Vec<usize>) {
        self.reapplying = false;
        self.reverting = false;
        self.run_batch_inner(ctx, ids, false, false, true);
    }

    /// switches boosts off in the background (the window never freezes on a slow revert).
    /// `carry`: keep per-plan power boosts when the power plan is switched back
    fn run_revert(&mut self, ctx: &egui::Context, ids: Vec<usize>, carry: bool) {
        self.reapplying = false;
        self.reverting = true;
        self.run_batch_inner(ctx, ids, false, true, carry);
    }

    /// boosts that are on now, applied again so every part of them is set (see Reapply)
    fn reapply_ids(&self) -> Vec<usize> {
        (0..self.tweaks.len()).filter(|&i| matches!(self.state[i], Status::On | Status::Pending) && !tweaks::reapply_skips(&self.tweaks[i])).collect()
    }

    fn reapply(&mut self, ctx: &egui::Context) {
        let ids = self.reapply_ids();
        self.reapplying = true;
        self.reverting = false;
        self.run_batch_inner(ctx, ids, true, false, true);
    }

    fn run_batch_inner(&mut self, ctx: &egui::Context, ids: Vec<usize>, force: bool, off: bool, carry_ok: bool) {
        if ids.is_empty() {
            return;
        }
        let job = self.batch.clone();
        *job.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Batch { running: true, progress: "starting...".into(), done: None };
        let mut b = self.backup.clone();
        let f = self.finals.clone();
        let c = ctx.clone();
        let mode = self.settings.restore_mode;
        std::thread::spawn(move || {
            let prog = |p: String| {
                job.lock().unwrap_or_else(std::sync::PoisonError::into_inner).progress = p;
                c.request_repaint();
            };
            let mut results = Vec::new();
            if !off && tweaks::restore_point_due(mode) {
                prog("creating a Windows restore point first (safety net)...".into());
                match tweaks::create_restore_point(mode == tweaks::RP_EVERY) {
                    Ok(_) => {
                        tweaks::mark_restore_point();
                        tweaks::log_change("Restore point created before optimizing");
                    }
                    Err(e) => results.push(("Restore point".to_string(), format!("skipped: {e}"))),
                }
            }
            let all = tweaks::all();
            let mut restart: Vec<String> = Vec::new();
            // a power plan switch in this batch would lose the per-plan boosts that are on now
            let plan_in = ids.iter().any(|&i| matches!(all[i].kind, tweaks::Kind::PowerPlan));
            let plan_in = plan_in && carry_ok;
            let carry = if plan_in { tweaks::plan_carry_before(&all, &b, &f) } else { Vec::new() };
            for i in ids {
                let t = &all[i];
                // a crash inside one boost must never leave the batch running forever
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    if off {
                        prog(format!("{} (back to your setting)...", t.name));
                        return Some(tweaks::revert(t, &mut b, &f));
                    }
                    let st = tweaks::status(t, &b, &f);
                    if st == Status::Unsupported || (!force && st != Status::Off) {
                        return None;
                    }
                    prog(format!("{}...", t.name));
                    Some(tweaks::apply(t, &mut b, &f))
                }))
                .unwrap_or_else(|_| Some(Err("skipped after an internal error (please report this)".to_string())));
                match r {
                    None => continue,
                    Some(Ok(())) => {
                        tweaks::log_change(&format!("{} {}", if off { "OFF " } else { "ON  " }, t.name));
                        if t.restart && t.id != "hags" {
                            restart.push(t.id.to_string());
                        }
                        results.push((t.name.to_string(), String::new()));
                    }
                    Some(Err(e)) => results.push((t.name.to_string(), e)),
                }
            }
            if plan_in {
                prog("keeping your power settings in the new power plan...".into());
                results.extend(tweaks::plan_carry_after(&all, &carry, &mut b, &f));
            }
            let mut j = job.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            j.running = false;
            j.done = Some((b, results, restart));
            c.request_repaint();
        });
    }

    fn overview_tab(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.label(RichText::new("System check").strong().size(22.0).color(HEAD));
            ui.label(RichText::new(format!("{}   |   first scan {}   |   checked {} s ago", self.win.version, self.first.date, self.scanned_at.elapsed().as_secs())).weak());
            ui.add_space(6.0);
            if self.checking && !self.first_done {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::Spinner::new());
                    ui.label("Checking your PC...");
                });
                return;
            }
            {
                let bj = self.batch.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if bj.running {
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::Spinner::new());
                        ui.colored_label(BLUE, format!("Optimizing: {}", bj.progress));
                    });
                }
            }

            let n = self.tweaks.len();
            let origins: Vec<Origin> = (0..n).map(|i| self.origin(i)).collect();
            let recv: Vec<bool> = self.tweaks.iter().map(|t| t.recommended).collect();
            let stuckv: Vec<bool> = (0..n).map(|i| self.is_stuck(i)).collect();
            let rec = |i: usize| recv[i];
            let waiting_i = |i: usize| origins[i] == Origin::WaitingRestart && !stuckv[i];
            let already = (0..n).filter(|&i| origins[i] == Origin::AlreadyOptimized).count();
            let by_boost = (0..n).filter(|&i| origins[i] == Origin::ByBoost).count();
            let waiting = (0..n).filter(|&i| waiting_i(i)).count();
            let rec_left = (0..n).filter(|&i| rec(i) && origins[i] == Origin::CanOptimize).count();
            let opt_left = (0..n).filter(|&i| !rec(i) && origins[i] == Origin::CanOptimize).count();
            let usable = |want: bool| (0..n).filter(|&i| rec(i) == want && origins[i] != Origin::NotSupported).count();
            let on = |want: bool| (0..n).filter(|&i| rec(i) == want && matches!(origins[i], Origin::AlreadyOptimized | Origin::ByBoost | Origin::WaitingRestart)).count();
            let (rec_on, rec_usable, opt_on, opt_usable) = (on(true), usable(true), on(false), usable(false));

            let mut cards: Vec<(usize, &str, &str, Color32)> = vec![
                (already, "already optimized", "before Floppa Boost or by you", ACCENT),
                (by_boost, "optimized by Floppa Boost", "old values backed up", BLUE),
            ];
            if waiting > 0 {
                cards.push((waiting, "waiting for restart", "already switched on", AMBER));
            }
            cards.push((rec_left, "recommended left", "\"Apply recommended\" does these", if rec_left == 0 { Color32::GRAY } else { AMBER }));
            cards.push((opt_left, "optional extras off", "pick the ones you want", Color32::GRAY));
            stat_grid(ui, &cards);
            ui.add_space(4.0);
            ui.add(egui::ProgressBar::new(rec_on as f32 / rec_usable.max(1) as f32).text(format!("{rec_on} of {rec_usable} recommended boosts on")).fill(PRIMARY));
            note(ui, &format!("Optional extras: {opt_on} of {opt_usable} on"), "They are smaller or come with a trade-off, so \"Apply recommended\" leaves them alone: switch on the ones you want below, or use \"Turn on all\". All recommended boosts on is the goal, not every switch.");
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let recn = (0..n).filter(|&i| self.tweaks[i].recommended && self.state[i] == Status::Off).count();
                if ui.add_enabled(recn > 0 && !self.busy_ui(), egui::Button::new(RichText::new(format!("Apply recommended ({recn})")).strong()).fill(PRIMARY)).clicked() {
                    self.optimize_rest(&ctx);
                }
                let all = self.all_todo(false).len();
                if ui.add_enabled(all > 0 && !self.busy_ui(), egui::Button::new(format!("Turn on all ({all})"))).on_hover_text("Every boost that is off, optional ones included. You see the ones that change how Windows works first.").clicked() {
                    self.confirm_all = true;
                }
                if ui.add_enabled(!self.busy_ui(), egui::Button::new("Scan again")).clicked() {
                    self.refresh_async(&ctx);
                    self.req = tweaks::requirements();
                    self.startup = startup::list();
                    self.system_checks(&ctx);
                    self.say("Scan finished", true);
                }
            });
            let rp = match self.settings.restore_mode {
                tweaks::RP_NEVER => "makes no restore point (your setting on the Boost tab)",
                tweaks::RP_EVERY => "makes a Windows restore point first",
                _ => "makes a Windows restore point first (once a day)",
            };
            note(ui, "Only switches on what is really off, so you never restart for nothing.", &format!("\"Apply recommended\" {rp}, then only switches on recommended boosts that are really off. Anything already active or waiting for a restart is left alone, so you never restart for nothing."));

            ui.add_space(10.0);
            let by_impact = |mut v: Vec<usize>| {
                v.sort_by_key(|&i| (self.tweaks[i].impact.rank(), i));
                v
            };
            // (title, explanation, rows, colour, folded by default)
            let sections: Vec<(&str, &str, Vec<usize>, Color32, bool)> = vec![
                ("Waiting for restart", "Switched on already: Windows uses them after your next restart.", (0..n).filter(|&i| waiting_i(i)).collect(), AMBER, false),
                ("Not active after a restart", "Windows or the driver didn't take these over after the restart.", (0..n).filter(|&i| origins[i] == Origin::WaitingRestart && stuckv[i]).collect(), AMBER, false),
                ("Recommended, not on yet", "\"Apply recommended\" switches these on, or flip them one by one.", by_impact((0..n).filter(|&i| rec(i) && origins[i] == Origin::CanOptimize).collect()), AMBER, false),
                ("Optional extras not on yet", "Most impactful first. Each one says what it does and, where there is one, its trade-off.", by_impact((0..n).filter(|&i| !rec(i) && origins[i] == Origin::CanOptimize).collect()), Color32::from_gray(200), false),
                ("Already optimized before Floppa Boost", "Windows or you had these set already. Nothing to do.", by_impact((0..n).filter(|&i| origins[i] == Origin::AlreadyOptimized).collect()), ACCENT, true),
                ("Optimized by Floppa Boost", "Switch any of them off to get your old value back.", by_impact((0..n).filter(|&i| origins[i] == Origin::ByBoost).collect()), BLUE, true),
                ("Not available on this PC", "Your hardware, driver or Windows version doesn't have these settings.", (0..n).filter(|&i| origins[i] == Origin::NotSupported).collect(), Color32::GRAY, true),
            ];
            for (title, expl, items, col, folded) in sections {
                if items.is_empty() {
                    continue;
                }
                let head = RichText::new(format!("{title} ({})", items.len())).strong().size(16.0).color(col);
                egui::CollapsingHeader::new(head).id_salt(title).default_open(!folded).show(ui, |ui| {
                    ui.label(RichText::new(expl).weak());
                    ui.add_space(2.0);
                    for i in items {
                        self.boost_row(ui, i, true);
                    }
                });
                ui.add_space(6.0);
            }

            // ---------- PC checks (read only) ----------
            ui.label(RichText::new("PC checks").strong().size(17.0).color(HEAD));
            ui.label(RichText::new("Read only: these are checked, never changed.").small().weak());
            let busy = self.slow_busy;
            for d in self.disks.clone() {
                let g = d.grade();
                let media = match d.media.as_str() {
                    "" if busy => " - checking drive type...".to_string(),
                    "" => String::new(),
                    m => format!(" - {m}"),
                };
                let advice = match g {
                    2 => "plenty of room",
                    1 => "getting low: keep at least 50 GB and 15 % free",
                    _ => "too full: Windows updates, the page file, shader caches and game patches need room. Free up space to at least 50 GB and 15 %",
                };
                check_row(ui, Some(g == 2), g == 1, &format!("{} {}: {:.0} GB free of {:.0} GB ({:.0} %){media}", d.label, d.letter, d.free_gb, d.total_gb, d.free_pct()), advice);
                if d.media == "HDD" && d.label.contains("FINALS") {
                    check_row(ui, Some(false), false, "THE FINALS is on a hard disk (HDD)", "Unreal Engine 5 streams the map while you play: move the game to an SSD for fewer stutters");
                }
            }
            if let Some((igpu, card)) = &self.monitor_igpu {
                check_row(ui, Some(false), false, &format!("Your main monitor runs on the processor's graphics ({igpu}), not on your {card}"), "the monitor cable is probably plugged into the motherboard: plug it into the graphics card's ports instead, or the game renders through the slow route and loses a lot of FPS");
            }
            let mut hz_set: Option<(u32, u32)> = None;
            let mut hz_answer: Option<bool> = None;
            if let Some((t, old, new)) = self.refresh_try {
                let left = 15u64.saturating_sub(t.elapsed().as_secs());
                check_row(ui, Some(false), true, &format!("Trying {new} Hz: does the picture look right?"), &format!("click Keep to save it, otherwise it goes back to {old} Hz in {left} s"));
                ui.horizontal_wrapped(|ui| {
                    if ui.button(format!("Keep {new} Hz")).clicked() {
                        hz_answer = Some(true);
                    }
                    if ui.button(format!("Back to {old} Hz")).clicked() {
                        hz_answer = Some(false);
                    }
                });
            } else {
                match &self.refresh_rate {
                    Some(r) if r.current + 1 >= r.max => check_row(ui, Some(true), false, &format!("Main monitor runs at its highest refresh rate: {} Hz ({}x{})", r.current, r.width, r.height), ""),
                    Some(r) => {
                        check_row(ui, Some(false), false, &format!("Main monitor runs at {} Hz, but it supports {} Hz at {}x{}", r.current, r.max, r.width, r.height), "the monitor shows fewer frames per second than it can. Set it here (you get 15 seconds to confirm the picture), or in Windows Display settings");
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button(format!("Set {} Hz now", r.max)).clicked() {
                                hz_set = Some((r.current, r.max));
                            }
                            if ui.small_button("Open display settings").clicked() {
                                open("ms-settings:display-advanced");
                            }
                        });
                    }
                    None => {}
                }
            }
            if let Some((old, new)) = hz_set {
                match checks::set_refresh_rate(new, false) {
                    Ok(()) => self.refresh_try = Some((Instant::now(), old, new)),
                    Err(e) => self.say(e, false),
                }
            }
            if let Some(keep) = hz_answer {
                if let Some((_, old, new)) = self.refresh_try.take() {
                    if keep {
                        match checks::set_refresh_rate(new, true) {
                            Ok(()) => self.say(format!("Saved: the monitor now runs at {new} Hz."), true),
                            Err(e) => self.say(e, false),
                        }
                    } else {
                        let _ = checks::set_refresh_rate(old, false);
                        self.say(format!("Back to {old} Hz."), true);
                    }
                    self.refresh_rate = checks::refresh_rate();
                }
            }
            // shown for information only: no age warning and no update advice (drivers are the user's business)
            for drv in &self.drivers {
                let txt = match drv.date {
                    Some(dt) => format!("{}: driver {} from {:04}-{:02}-{:02}", drv.gpu, drv.version, dt.0, dt.1, dt.2),
                    None => format!("{}: driver {}", drv.gpu, drv.version),
                };
                check_row(ui, None, false, &txt, "");
            }
            let cpu = tweaks::cpu_name();
            if !cpu.is_empty() {
                let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);
                if tweaks::dual_ccd_x3d() {
                    check_row(ui, Some(false), true, &format!("{cpu} ({threads} threads)"), "dual-chiplet X3D: keep the Balanced plan, Game Mode on and AMD's chipset driver installed (it moves games to the cache cores). Floppa Boost skips the tweaks that would get in the way");
                } else {
                    check_row(ui, Some(true), false, &format!("{cpu} ({threads} threads)"), "");
                }
            }
            if let Some(false) = checks::on_ac_power() {
                check_row(ui, Some(false), false, "Laptop is running on battery", "plug it in: on battery Windows and the CPU limit performance a lot, and the plugged-in tweaks don't apply");
            }
            if checks::restart_pending() {
                check_row(ui, Some(false), true, "Windows is waiting for a restart (updates)", "until you restart, update services keep working in the background and cost performance");
            }
            match self.slow_result.as_ref().and_then(|s| s.cpu_load) {
                Some(l) if l >= 25.0 => check_row(ui, Some(false), l < 50.0, &format!("CPU busy at idle: {l:.0} %"), "something runs in the background: check Task Manager (sort by CPU) and the Startup apps tab before playing"),
                Some(l) => check_row(ui, Some(true), false, &format!("CPU at idle: {l:.0} % used"), ""),
                None if self.slow_busy => check_row(ui, None, false, "Measuring CPU load...", ""),
                None => {}
            }
            let heavy = self.slow_result.as_ref().map(|s| s.heavy.clone()).unwrap_or_default();
            if !heavy.is_empty() {
                let total: u64 = heavy.iter().map(|h| h.1).sum();
                check_row(ui, Some(false), total < 2048, "Apps using RAM in the background", "close what you don't need before playing; Close works like clicking X, so apps can save first");
                let mut closed = None;
                for (n, mb) in &heavy {
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space(70.0);
                        let size = if *mb >= 1024 { format!("{:.1} GB", *mb as f64 / 1024.0) } else { format!("{mb} MB") };
                        ui.label(RichText::new(format!("{n}: {size}")).monospace());
                        if ui.small_button("Close").clicked() {
                            closed = Some((n.clone(), checks::close_app(n)));
                        }
                    });
                }
                if let Some((n, r)) = closed {
                    match r {
                        Ok(()) => {
                            self.say(format!("{n} closed"), true);
                            if let Some(sl) = self.slow_result.as_mut() {
                                sl.heavy.retain(|h| h.0 != n);
                            }
                        }
                        Err(e) => self.say(format!("{n}: {e}"), false),
                    }
                }
            }
            if let Some(sl) = &self.slow_result {
                match sl.cpu_limit {
                    Some(l) if l < 90 => check_row(ui, Some(false), l >= 75, &format!("CPU is held back to {l} % of its normal speed"), "Windows reports a power or heat limit: plug in the charger (laptop), check that the CPU cooler and fans work and are not full of dust, and use the Power boosts"),
                    Some(_) => check_row(ui, Some(true), false, "CPU runs without power or heat limits", ""),
                    None => {}
                }
                if let Some((name, cur, max)) = &sl.pcie {
                    if cur < max {
                        check_row(ui, Some(false), false, &format!("{name} runs with {cur} PCIe lanes, it supports {max}"), "the card usually sits in a lower slot, is not fully seated, or a riser cable limits it: put it in the top long slot (PC off and unplugged) for full bandwidth");
                    } else {
                        check_row(ui, Some(true), false, &format!("{name} uses all {max} PCIe lanes"), "");
                    }
                }
            }
            if let Some(sl) = &self.slow_result {
                if let Some(v) = &sl.amd_chipset {
                    const MIN: &str = "7.01.08.129";
                    if v.is_empty() {
                        check_row(ui, Some(false), false, "AMD chipset driver not found", "install the newest \"AMD Chipset Software\" for your socket (AM5: Ryzen 7000/9000) from amd.com and restart: it brings AMD's power management and game compatibility drivers");
                    } else if !checks::version_at_least(v, MIN) {
                        check_row(ui, None, false, &format!("AMD chipset driver {v}"), "");
                    } else {
                        check_row(ui, Some(true), false, &format!("AMD chipset driver {v}"), "");
                    }
                }
                if let Some((svc, gamebar)) = &sl.x3d {
                    if svc == "Running" {
                        check_row(ui, Some(true), false, "AMD 3D V-Cache optimizer is running (games use the V-Cache cores)", "");
                    } else {
                        check_row(ui, Some(false), false, &format!("AMD 3D V-Cache optimizer: {}", if svc == "Missing" { "not installed" } else { svc.as_str() }), "your dual-chiplet X3D CPU needs it to put games on the V-Cache cores: install the newest AMD chipset driver from amd.com and restart");
                    }
                    if !gamebar {
                        check_row(ui, Some(false), false, "Xbox Game Bar is not installed", "AMD's X3D game detection relies on it: install Xbox Game Bar from the Microsoft Store (no account needed)");
                    }
                }
                let hdd: Vec<char> = sl.media.iter().filter(|(_, m)| m == "HDD").map(|(l, _)| *l).collect();
                let has_ssd = sl.media.iter().any(|(_, m)| m == "SSD");
                if has_ssd {
                    for l in sl.pagefile_drives.iter().filter(|l| hdd.contains(l)) {
                        check_row(ui, Some(false), true, &format!("Page file is on a hard disk ({l}:)"), "when RAM gets full, Windows swaps to the slow HDD and the game stutters: in System > About > Advanced system settings > Performance > Advanced > Virtual memory, put the page file on your SSD (System managed) instead");
                    }
                }
                if sl.wifi_only == Some(true) {
                    check_row(ui, Some(false), true, "You're online over Wi-Fi", "a network cable gives lower and steadier ping in THE FINALS; on Wi-Fi, the Network boosts (Wi-Fi power saving off, Location services off) help a little");
                }
                for (name, advice) in &sl.fps_apps {
                    check_row(ui, Some(false), true, &format!("{name} is running"), advice);
                }
            }
            let gpu = self.slow_result.as_ref().map(|s| s.gpu.clone()).unwrap_or_default();
            if !gpu.is_empty() {
                let total: u32 = gpu.iter().map(|g| g.1).sum();
                check_row(ui, Some(false), total < 10, "Apps using your graphics card in the background", "these take GPU time from THE FINALS (video in a browser, animated wallpapers, streams); close them or pause the video before playing");
                let mut closed = None;
                for (n, u) in &gpu {
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space(70.0);
                        ui.label(RichText::new(format!("{n}: {u} % GPU")).monospace());
                        if ui.small_button("Close").clicked() {
                            closed = Some((n.clone(), checks::close_app(n)));
                        }
                    });
                }
                if let Some((n, r)) = closed {
                    match r {
                        Ok(()) => {
                            self.say(format!("{n} closed"), true);
                            if let Some(sl) = self.slow_result.as_mut() {
                                sl.gpu.retain(|g| g.0 != n);
                                sl.heavy.retain(|h| h.0 != n);
                            }
                        }
                        Err(e) => self.say(format!("{n}: {e}"), false),
                    }
                }
            } else if self.slow_result.is_some() {
                check_row(ui, Some(true), false, "No apps using the graphics card in the background", "");
            }
            let mem = checks::memory_load();
            ui.horizontal_wrapped(|ui| {
                if mem >= 70 {
                    check_row(ui, Some(false), mem < 85, &format!("{mem} % of RAM in use before the game even starts"), "close browsers, launchers and Discord video before playing");
                } else {
                    check_row(ui, Some(true), false, &format!("{mem} % of RAM in use"), "");
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.add_space(70.0);
                if ui.small_button("Free standby memory").on_hover_text("Empties Windows' file cache in RAM (like Microsoft RAMMap > Empty Standby List). Nothing is lost; Windows refills it as needed. Useful right before starting THE FINALS on PCs with 16 GB or less.").clicked() {
                    match checks::free_standby() {
                        Ok((b, a)) => self.say(format!("Standby memory freed: RAM in use {b} % -> {a} %"), true),
                        Err(e) => self.say(format!("Free standby memory: {e}"), false),
                    }
                }
            });
            if let Some((count, gen, speed, rated)) = self.slow_result.as_ref().and_then(|s| s.ram) {
                let ddr = if gen > 0 { format!("DDR{gen}") } else { "RAM".into() };
                if count == 1 {
                    check_row(ui, Some(false), true, &format!("Only 1 RAM stick ({ddr}-{speed}): single channel"), "a second matching stick doubles memory bandwidth; tests show clearly higher 1% lows in CPU-heavy games like THE FINALS (laptops with soldered RAM may still be dual channel)");
                } else {
                    check_row(ui, Some(true), false, &format!("{count} RAM sticks ({ddr}-{speed}): dual channel"), "");
                }
                let jedec = (gen == 4 && speed <= 2400) || (gen == 5 && speed <= 4800);
                if jedec {
                    check_row(ui, Some(false), true, &format!("RAM runs at {ddr}-{speed}, the basic default speed (rated {rated})"), "the XMP / EXPO profile is probably off. Turning it on is a BIOS setting and your decision; Floppa Boost never changes the BIOS");
                }
            }
            let ram = checks::ram_gb();
            let (rok, rwarn, rtip) = if ram >= 15.0 {
                (Some(true), false, "")
            } else if ram >= 11.5 {
                (Some(false), true, "THE FINALS needs 12 GB minimum, 16 GB recommended: close browsers and Discord video while playing")
            } else {
                (Some(false), false, "below THE FINALS' 12 GB minimum: expect stutters, more RAM is the biggest upgrade")
            };
            check_row(ui, rok, rwarn, &format!("{ram:.0} GB RAM"), rtip);
            check_row(ui, Some(self.pagefile_on), false, if self.pagefile_on { "Page file is on" } else { "Page file is switched OFF" }, if self.pagefile_on { "" } else { "Unreal Engine games can crash without it: set it back to \"Automatically manage\" in System > Advanced > Performance > Virtual memory" });

            ui.add_space(10.0);
            ui.label(RichText::new("THE FINALS").strong().size(17.0).color(HEAD));
            let open_items = self.finals_attention();
            ui.horizontal_wrapped(|ui| {
                if open_items.is_empty() {
                    check_row(ui, Some(true), false, "Ready to play: anti-cheat requirements met, game found", "");
                } else {
                    check_row(ui, Some(false), true, &format!("{} to check: {}", plural(open_items.len(), "thing", "things"), open_items.join(", ")), "");
                }
                if ui.small_button("Open game info").clicked() {
                    self.tab = Tab::FinalsInfo;
                    self.req = tweaks::requirements();
                }
            });
            let on_startup = self.startup.iter().filter(|a| a.enabled).count();
            ui.horizontal_wrapped(|ui| {
                ui.add_space(70.0);
                ui.label(format!("{on_startup} apps start with Windows"));
                if ui.small_button("Manage startup apps").clicked() {
                    self.tab = Tab::Startup;
                }
            });

            let hist = tweaks::history(12);
            if !hist.is_empty() {
                ui.add_space(10.0);
                ui.label(RichText::new("Recent changes").strong().size(17.0).color(HEAD));
                for line in hist {
                    ui.label(RichText::new(line).small().monospace());
                }
                ui.label(RichText::new("Full list: %APPDATA%\\FloppaBoost\\history.log").small().weak());
            }
        });
    }

    fn say(&mut self, msg: impl Into<String>, ok: bool) {
        self.status = Some((msg.into(), ok, Instant::now()));
    }

    /// a switch flipped in a list: with "before every change", switching on goes through the
    /// background batch (restore point first, window stays responsive)
    /// a switch flipped in a list: always done in the background, so a slow PowerShell or
    /// network change never freezes the window (restore point first when the setting asks for it)
    fn flip(&mut self, ctx: &egui::Context, i: usize, on: bool) {
        if on {
            self.run_batch(ctx, vec![i]);
        } else {
            self.run_revert(ctx, vec![i], true);
        }
    }

    /// left navigation: app name, one row per page (drawn with shapes, no glyphs)
    fn nav(&mut self, ui: &mut egui::Ui) {
        ui.add_space(14.0);
        ui.label(RichText::new("Floppa Boost").strong().size(19.0).color(HEAD));
        ui.label(RichText::new(format!("Version {}", crate::VERSION)).small().weak());
        ui.add_space(18.0);
        // (page, name, indent); None = a group heading
        let items: [(Option<Tab>, &str, f32); 7] = [
            (Some(Tab::Overview), "Overview", 0.0),
            (Some(Tab::Boost), "Boost", 0.0),
            (Some(Tab::Clean), "Clean up", 0.0),
            (Some(Tab::Startup), "Startup and apps", 0.0),
            (None, "THE FINALS", 0.0),
            (Some(Tab::FinalsInfo), "Game info", 12.0),
            (Some(Tab::Finals), "Game settings", 12.0),
        ];
        for (t, name, indent) in items {
            let Some(t) = t else {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_space(14.0);
                    ui.label(RichText::new(name).small().strong().color(Color32::from_rgb(140, 148, 162)));
                });
                ui.add_space(2.0);
                continue;
            };
            let sel = self.tab == t;
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 36.0), egui::Sense::click());
            let p = ui.painter();
            if sel {
                p.rect_filled(rect, 7.0, Color32::from_rgb(44, 52, 68));
                p.rect_filled(egui::Rect::from_min_size(rect.left_top() + egui::vec2(0.0, 8.0), egui::vec2(3.0, rect.height() - 16.0)), 2.0, PRIMARY);
            } else if resp.hovered() {
                p.rect_filled(rect, 7.0, Color32::from_rgb(38, 42, 50));
            }
            p.text(
                rect.left_center() + egui::vec2(14.0 + indent, 0.0),
                egui::Align2::LEFT_CENTER,
                name,
                egui::FontId::proportional(14.5),
                if sel { HEAD } else { Color32::from_rgb(170, 176, 188) },
            );
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                self.tab = t;
                if t == Tab::Startup {
                    self.startup = startup::list();
                }
                if t == Tab::Clean && self.clean_sizes.is_none() {
                    self.start_clean_scan(ui.ctx());
                }
                if t == Tab::Finals || t == Tab::FinalsInfo || t == Tab::Overview {
                    self.req = tweaks::requirements();
                }
            }
            ui.add_space(2.0);
        }
    }

    fn top(&mut self, ui: &mut egui::Ui) {
        {
            use crate::update::State;
            use std::sync::atomic::Ordering;
            let st = self.upd.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
            let busy_now = self.busy.load(Ordering::SeqCst);
            ui.horizontal_wrapped(|ui| {
                match &st {
                    State::Downloading(v) => {
                        ui.add(egui::Spinner::new());
                        ui.colored_label(BLUE, format!("Downloading update v{v}..."));
                    }
                    State::Ready(v) if busy_now => {
                        ui.colored_label(BLUE, format!("v{v} is ready: restarting when the current job is done"));
                    }
                    State::Ready(v) => {
                        ui.colored_label(ACCENT, format!("v{v} installed, restarting..."));
                    }
                    State::Failed(e) => {
                        ui.label(RichText::new(format!("Update check: {e}")).small().color(AMBER));
                    }
                    State::UpToDate => {
                        ui.label(RichText::new(format!("v{} is the newest version", crate::VERSION)).small().weak());
                    }
                    State::Available(v) => {
                        ui.colored_label(BLUE, format!("v{v} is available, you have v{}", crate::VERSION));
                        if ui.small_button("Install").on_hover_text("Downloads it from floppaboost.pages.dev, then Floppa Boost restarts").clicked() {
                            *self.install.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(v.clone());
                            self.check_now.store(true, Ordering::SeqCst);
                        }
                        ui.hyperlink_to(RichText::new("What's new").small(), format!("{}/patch-notes/", crate::update::BASE));
                    }
                    State::Manual => {
                        ui.label(RichText::new(format!("v{}: automatic updates are off", crate::VERSION)).small().weak());
                    }
                    State::Checking => {
                        ui.add(egui::Spinner::new());
                        ui.label(RichText::new("Checking for updates...").small().weak());
                    }
                }
                if matches!(st, State::UpToDate | State::Failed(_) | State::Manual) && ui.small_button("Check for updates").clicked() {
                    self.check_now.store(true, Ordering::SeqCst);
                    *self.upd.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = State::Checking;
                }
                let mut auto = self.settings.auto_update();
                if ui.checkbox(&mut auto, RichText::new("Update automatically (looks every 30 min)").small()).changed() {
                    self.allow_updates(auto);
                }
            });
            if self.after_update {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(ACCENT, format!("Updated to v{}: {}", crate::VERSION, crate::WHATS_NEW));
                    if ui.small_button("OK").clicked() {
                        self.after_update = false;
                    }
                });
            }
        }
        {
            let bj = self.batch.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if bj.running && self.tab != Tab::Overview {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::Spinner::new());
                    ui.colored_label(BLUE, format!("Optimizing: {}", bj.progress));
                });
            }
        }
        if self.checking && !self.first_done && self.tab == Tab::Boost {
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Spinner::new());
                ui.label("Checking your PC...");
            });
        }
        if !self.admin {
            banner(ui, RED, "Not running as administrator: right-click FloppaBoost.exe > Run as administrator.", "System-wide boosts fail without administrator rights.");
        }
        let reasons = self.restart_reasons();
        if !reasons.is_empty() {
            let list = if reasons.len() > 3 { format!("{} and {} more", reasons[..3].join(", "), reasons.len() - 3) } else { reasons.join(", ") };
            let fs = if self.fast_startup { " (\"Shut down\" and power on doesn't count while Fast Startup is on)" } else { "" };
            let up = tweaks::uptime_secs();
            let ago = if up < 3600 { format!("{} min", up / 60) } else if up < 48 * 3600 { format!("{} h", up / 3600) } else { format!("{} days", up / 86400) };
            banner(ui, AMBER, &format!("Restart to finish: {list}"), &format!("Use Start > Power > Restart{fs}. Last real restart: {ago} ago."));
        }
        let stuck = self.stuck_names();
        if !stuck.is_empty() {
            banner(ui, AMBER, &format!("Still not active after a restart: {}", stuck.join(", ")), "The Overview explains why.");
        }
    }

    /// boosts "Turn on all" would switch on: off now, available, never BitLocker
    fn all_todo(&self, skip_tradeoffs: bool) -> Vec<usize> {
        (0..self.tweaks.len())
            // never in "Turn on all": BitLocker (asked separately) and the Steam overlay (not recommended, needs Steam closed)
            .filter(|&i| self.state[i] == Status::Off && self.tweaks[i].id != "bitlocker_off" && self.tweaks[i].id != "steam_overlay_finals")
            .filter(|&i| !skip_tradeoffs || tweaks::trade_off(self.tweaks[i].id).is_none())
            .collect()
    }

    fn matches_filter(&self, i: usize) -> bool {
        let t = &self.tweaks[i];
        if self.filter_cat.is_some_and(|c| c != t.category) || (self.filter_rec && !t.recommended) {
            return false;
        }
        let ok = match self.filter_show {
            Show::All => true,
            Show::NotOn => self.state[i] == Status::Off,
            Show::On => matches!(self.state[i], Status::On | Status::Pending),
            Show::NotAvailable => self.state[i] == Status::Unsupported,
        };
        if !ok {
            return false;
        }
        let q = self.filter_text.trim().to_lowercase();
        q.is_empty() || t.name.to_lowercase().contains(&q) || t.desc.to_lowercase().contains(&q) || t.category.title().to_lowercase().contains(&q)
    }

    fn boost_tab(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let busy = self.busy_ui();
        // ---- actions ----
        ui.horizontal_wrapped(|ui| {
            let todo: Vec<usize> = (0..self.tweaks.len()).filter(|&i| self.tweaks[i].recommended && self.state[i] == Status::Off).collect();
            let label = if todo.is_empty() { "All recommended boosts are on".to_string() } else { format!("Apply recommended ({})", todo.len()) };
            if ui
                .add_enabled(!todo.is_empty() && !busy, egui::Button::new(RichText::new(label).strong()).fill(PRIMARY))
                .on_hover_text("Switches on every boost marked Recommended that is still off. A restore point is made first, as set under Restore points.")
                .clicked()
            {
                self.optimize_rest(&ctx);
            }
            let all = self.all_todo(false).len();
            let label = if all == 0 { "Everything is on".to_string() } else { format!("Turn on all ({all})") };
            if ui
                .add_enabled(all > 0 && !busy, egui::Button::new(RichText::new(label).strong()).fill(Color32::from_rgb(52, 60, 76)))
                .on_hover_text("Switches on every boost that is off, optional ones included. You see the ones that change how Windows works before anything happens.")
                .clicked()
            {
                self.confirm_all = true;
            }
            let again = self.reapply_ids().len();
            if ui
                .add_enabled(again > 0 && !busy, egui::Button::new(format!("Reapply ({again})")))
                .on_hover_text("Applies every boost that is on again, also the ones Windows or you had on before. Fixes settings that Windows, an update or another tool changed back, and boosts that only looked finished. Removals (Windows features, pen input, BitLocker, reserved storage) are left out. A restore point is made first, as set under Restore points.")
                .clicked()
            {
                self.reapply(&ctx);
            }
            if !self.errors.is_empty() && ui.button(RichText::new(format!("Problems ({})", self.errors.len())).color(RED)).on_hover_text("Every boost whose last change failed, with the reason").clicked() {
                self.open_problems();
            }
            ui.separator();
            let rp = if self.restore_busy { "Creating restore point..." } else { "Create restore point" };
            if ui.add_enabled(!self.restore_busy, egui::Button::new(rp)).clicked() {
                self.restore_busy = true;
                let slot = self.restore.clone();
                let c = ctx.clone();
                std::thread::spawn(move || {
                    let r = tweaks::create_restore_point(true);
                    *slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(r);
                    c.request_repaint();
                });
            }
            let mine = |s: &Self, i: usize| s.backup.has(s.tweaks[i].id) || tweaks::is_queued(&s.tweaks[i], &s.backup);
            let any = (0..self.tweaks.len()).any(|i| mine(self, i));
            if ui.add_enabled(any && !busy, egui::Button::new("Revert everything")).on_hover_text("Puts back your original value for everything Floppa Boost changed, and cancels network boosts waiting for a restart.").clicked() {
                // in the background; no carrying power settings over, they are all reverted anyway
                let ids: Vec<usize> = (0..self.tweaks.len()).filter(|&i| mine(self, i)).collect();
                self.run_revert(&ctx, ids, false);
            }
        });
        ui.horizontal_wrapped(|ui| {
            let mut ld = self.settings.leave_defender;
            if ui
                .add_enabled(!busy, egui::Checkbox::new(&mut ld, "Leave Windows Defender untouched"))
                .on_hover_text("Skips all Defender boosts (THE FINALS folder and process exclusions, lighter Defender scans), also in Apply recommended and Turn on all. Anything Floppa Boost already changed in Defender can still be switched back.")
                .changed()
            {
                self.settings.leave_defender = ld;
                self.settings.save();
                tweaks::LEAVE_DEFENDER.store(ld, std::sync::atomic::Ordering::SeqCst);
                self.refresh_async(&ctx);
                self.say(if ld { "Windows Defender settings will be left untouched" } else { "Defender boosts are available again" }, true);
            }
            let mut now = self.settings.net_now;
            if ui
                .add_enabled(!busy, egui::Checkbox::new(&mut now, "Apply network boosts right away"))
                .on_hover_text("Network adapter boosts make Windows restart the adapter, so your internet drops for a few seconds (games disconnect, calls drop). Off (default): they wait and are applied by themselves right after your next restart and sign-in. On: they are applied immediately.")
                .changed()
            {
                self.settings.net_now = now;
                self.settings.save();
                tweaks::NET_LATER.store(!now, std::sync::atomic::Ordering::SeqCst);
                self.say(if now { "Network boosts now apply right away (your internet reconnects for a few seconds)" } else { "Network boosts now wait for your next restart" }, true);
            }
            ui.add_space(8.0);
            ui.label("Restore points");
            let mut rp = self.settings.restore_mode;
            let name = |m: u8| match m {
                tweaks::RP_NEVER => "Never (saves disk space)",
                tweaks::RP_EVERY => "Before every change (safest)",
                _ => "Once a day, before the first change",
            };
            egui::ComboBox::from_id_salt("rp_mode").selected_text(name(rp)).width(260.0).show_ui(ui, |ui| {
                for m in [tweaks::RP_DAILY, tweaks::RP_EVERY, tweaks::RP_NEVER] {
                    ui.selectable_value(&mut rp, m, name(m));
                }
            }).response.on_hover_text("A Windows restore point can take a few hundred MB to a few GB (Windows deletes the oldest ones when its space is full). Every switch can be turned back off either way: Floppa Boost keeps your old values itself.");
            if rp != self.settings.restore_mode {
                self.settings.restore_mode = rp;
                self.settings.save();
                self.say(format!("Restore points: {}", name(rp)), true);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Every switch can be turned back off and restores your exact old value.").weak());
        });
        ui.add_space(4.0);

        // ---- filters ----
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.filter_text).hint_text("Search boosts").desired_width(190.0));
                ui.label("Show");
                egui::ComboBox::from_id_salt("boost_show").selected_text(self.filter_show.label()).show_ui(ui, |ui| {
                    for s in [Show::All, Show::NotOn, Show::On, Show::NotAvailable] {
                        ui.selectable_value(&mut self.filter_show, s, s.label());
                    }
                });
                ui.label("Category");
                egui::ComboBox::from_id_salt("boost_cat").selected_text(self.filter_cat.map_or("All", |c| c.title())).width(230.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.filter_cat, None, "All");
                    for c in CATS {
                        ui.selectable_value(&mut self.filter_cat, Some(c), c.title());
                    }
                });
                ui.checkbox(&mut self.filter_rec, "Recommended only");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Order");
                let mut by_cat = self.settings.sort_by_category;
                ui.selectable_value(&mut by_cat, false, "Most impactful first");
                ui.selectable_value(&mut by_cat, true, "By category");
                if by_cat != self.settings.sort_by_category {
                    self.settings.sort_by_category = by_cat;
                    self.settings.save();
                }
                let filtered = !self.filter_text.trim().is_empty() || self.filter_cat.is_some() || self.filter_show != Show::All || self.filter_rec;
                if filtered && ui.button("Clear filters").clicked() {
                    self.filter_text.clear();
                    self.filter_cat = None;
                    self.filter_show = Show::All;
                    self.filter_rec = false;
                }
                let on = self.state.iter().filter(|s| matches!(s, Status::On | Status::Pending)).count();
                let off = self.state.iter().filter(|s| **s == Status::Off).count();
                let na = self.state.iter().filter(|s| **s == Status::Unsupported).count();
                ui.label(RichText::new(format!("{on} on, {off} not on yet, {na} not available here")).weak());
            });
        });
        ui.add_space(4.0);

        // ---- list ----
        let shown: Vec<usize> = (0..self.tweaks.len()).filter(|&i| self.matches_filter(i)).collect();
        let by_cat = self.settings.sort_by_category;
        // groups: (title, explanation, members); inside a group most impactful first, then list order
        let mut groups: Vec<(String, &'static str, Vec<usize>)> = Vec::new();
        if by_cat {
            for c in CATS {
                let mut m: Vec<usize> = shown.iter().copied().filter(|&i| self.tweaks[i].category == c).collect();
                m.sort_by_key(|&i| (self.tweaks[i].impact.rank(), i));
                groups.push((c.title().to_string(), "", m));
            }
        } else {
            for (imp, why) in [
                (Impact::High, "The biggest levers for FPS and smooth frame times in THE FINALS."),
                (Impact::Medium, "Clear gains, or big ones on PCs where Windows or another tool changed the setting."),
                (Impact::Low, "Small gains: fewer hitches, less background work, steadier ping."),
                (Impact::Minimal, "No FPS effect expected: privacy, disk space, tidy-up and looks."),
            ] {
                let mut m: Vec<usize> = shown.iter().copied().filter(|&i| self.tweaks[i].impact == imp).collect();
                m.sort_by_key(|&i| (CATS.iter().position(|c| *c == self.tweaks[i].category).unwrap_or(99), i));
                groups.push((imp.label().to_string(), why, m));
            }
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if shown.is_empty() {
                ui.add_space(20.0);
                ui.label(RichText::new("No boost matches these filters.").size(15.0));
                return;
            }
            for (title, why, members) in groups {
                if members.is_empty() {
                    continue;
                }
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&title).strong().size(17.0).color(HEAD));
                    ui.label(RichText::new(format!("{}", members.len())).weak());
                });
                if !why.is_empty() {
                    ui.label(RichText::new(why).weak());
                }
                ui.add_space(2.0);
                for i in members {
                    self.boost_row(ui, i, by_cat);
                }
            }
        });

    }

    /// "Turn on all" confirmation, shown over any tab
    /// all boosts whose last change failed, as a list
    fn open_problems(&mut self) {
        let mut items: Vec<(String, String)> = self.tweaks.iter().filter_map(|t| self.errors.get(t.id).map(|e| (t.name.to_string(), e.clone()))).collect();
        items.sort();
        let title = format!("{} with a problem", plural(items.len(), "boost", "boosts"));
        self.report = Some((title, items));
    }

    fn report_window(&mut self, ctx: &egui::Context) {
        let Some((title, items)) = self.report.clone() else { return };
        let mut close = false;
        egui::Window::new("What didn't work")
            .collapsible(false)
            .resizable(true)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .default_width(620.0)
            .show(ctx, |ui| {
                ui.label(RichText::new(&title).strong().color(RED));
                ui.label(RichText::new("Everything else was applied. Nothing here was half-changed: a boost that failed keeps your old setting or its backup.").small().weak());
                ui.add_space(4.0);
                egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    for (name, e) in &items {
                        card().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(name).strong());
                            ui.label(RichText::new(e).color(Color32::from_gray(205)));
                        });
                    }
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Copy list").on_hover_text("Copies the list as text, for example to report a problem").clicked() {
                        let text: String = items.iter().map(|(n, e)| format!("{n}: {e}\n")).collect();
                        ui.ctx().copy_text(format!("Floppa Boost v{} - {title}\n{text}", crate::VERSION));
                    }
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            });
        if close {
            self.report = None;
        }
    }

    fn confirm_all_window(&mut self, ctx: &egui::Context) {
        if self.confirm_all {
            let all = self.all_todo(false);
            let safe = self.all_todo(true);
            let with: Vec<usize> = all.iter().copied().filter(|i| !safe.contains(i)).collect();
            let mut close = false;
            let mut run: Option<Vec<usize>> = None;
            egui::Window::new("Turn on all boosts")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .default_width(560.0)
                .show(ctx, |ui| {
                    let rp = match self.settings.restore_mode {
                        tweaks::RP_NEVER => "No restore point is made (your setting)",
                        tweaks::RP_EVERY => "A restore point is made first",
                        _ => "A restore point is made first (once a day)",
                    };
                    ui.label(format!("This switches on {} that {} off now. {rp}, and every switch can be turned back off later.", plural(all.len(), "boost", "boosts"), if all.len() == 1 { "is" } else { "are" }));
                    if !with.is_empty() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("{} of them change how Windows works:", with.len())).strong());
                        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                            for &i in &with {
                                ui.label(format!("{}: {}", self.tweaks[i].name, tweaks::trade_off(self.tweaks[i].id).unwrap_or("")));
                            }
                        });
                    }
                    if self.state.iter().zip(&self.tweaks).any(|(s, t)| t.id == "bitlocker_off" && *s == Status::Off) {
                        ui.add_space(4.0);
                        ui.label(RichText::new("BitLocker is never part of Turn on all: switch it yourself if you want your drive decrypted.").weak());
                    }
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::Button::new(RichText::new(if all.len() == 1 { "Turn it on".to_string() } else { format!("Turn on all {}", all.len()) }).strong()).fill(Color32::from_rgb(52, 60, 76))).clicked() {
                            run = Some(all.clone());
                        }
                        if !with.is_empty() && !safe.is_empty() && ui.button(format!("Turn on {} (skip these {})", safe.len(), with.len())).clicked() {
                            run = Some(safe.clone());
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                });
            if let Some(ids) = run {
                self.confirm_all = false;
                self.run_batch(ctx, ids);
            } else if close {
                self.confirm_all = false;
            }
        }
    }

    fn boost_row(&mut self, ui: &mut egui::Ui, i: usize, show_impact: bool) {
        let mut toggle_open: Option<&'static str> = None;
        let mut flip = None;
        let mut retry = false;
        let unsupported = self.state[i] == Status::Unsupported;
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let mut on = self.on(i);
                let can = !unsupported && !self.busy_ui();
                if ui.add_enabled_ui(can, |ui| toggle(ui, &mut on)).inner.clicked() && can {
                    flip = Some(on);
                }
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    let t = &self.tweaks[i];
                    ui.horizontal_wrapped(|ui| {
                        let name = RichText::new(t.name).strong().size(16.0);
                        ui.label(if unsupported { name.weak() } else { name });
                        if show_impact {
                            let col = match t.impact {
                                Impact::High => ACCENT,
                                Impact::Medium => BLUE,
                                Impact::Low => Color32::from_gray(170),
                                Impact::Minimal => Color32::from_gray(120),
                            };
                            badge(ui, t.impact.label(), col);
                        }
                        if t.recommended {
                            badge(ui, "Recommended", Color32::from_gray(200));
                        }
                        if t.restart {
                            badge(ui, "Restart", AMBER);
                        }
                    });
                    let col = origin_color(self.origin(i));
                    ui.label(RichText::new(self.origin_note(i)).small().color(col));
                    if let Some(e) = self.errors.get(t.id) {
                        ui.label(RichText::new(format!("Last try failed: {e}")).small().color(RED));
                    }
                    let open = self.expanded.contains(t.id);
                    let short = summary(t.desc);
                    let text = if open { t.desc } else { short };
                    ui.label(RichText::new(text).color(Color32::from_gray(if unsupported { 140 } else { 205 })));
                    if short.len() < t.desc.len() {
                        let l = ui.add(egui::Label::new(RichText::new(if open { "Less" } else { "Details" }).small().color(BLUE)).sense(egui::Sense::click()));
                        if l.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            toggle_open = Some(t.id);
                        }
                    }
                    if let Some(w) = tweaks::trade_off(t.id) {
                        ui.label(RichText::new(format!("Trade-off: {w}.")).small().color(AMBER));
                    }
                    if tweaks::reconnects(t) && !unsupported {
                        let w = if self.settings.net_now {
                            "Reconnects your internet for a few seconds, right away (not during a match)"
                        } else {
                            "Reconnects your internet for a few seconds: applied after your next restart"
                        };
                        ui.label(RichText::new(w).small().color(AMBER));
                    }
                    if unsupported && (self.backup.refused_count(t.id) > 0 || tweaks::keeps_coming_back(t, &self.backup)) && ui.add_enabled(!self.busy_ui(), egui::Button::new("Try again")).clicked() {
                        retry = true;
                    }
                });
            });
        });
        if let Some(id) = toggle_open {
            if !self.expanded.remove(id) {
                self.expanded.insert(id);
            }
        }
        if let Some(on) = flip {
            let ctx = ui.ctx().clone();
            self.flip(&ctx, i, on);
        }
        if retry {
            let id = self.tweaks[i].id;
            let back = tweaks::keeps_coming_back(&self.tweaks[i], &self.backup);
            self.backup.clear_refused(id);
            self.backup.save();
            // run_batch checks the status itself in the background; a task boost whose tasks came
            // back is forced, the others only run when they are off
            let ctx = ui.ctx().clone();
            if back {
                self.reapplying = false;
                self.reverting = false;
                self.run_batch_inner(&ctx, vec![i], true, false, true);
            } else {
                self.run_batch(&ctx, vec![i]);
            }
        }
    }

    /// THE FINALS > Game info: where the game is, whether it can start, recent crashes, what is left out
    fn finals_info_tab(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.label(RichText::new("THE FINALS: game info").strong().size(22.0).color(HEAD));
            ui.add_space(6.0);
            ui.label(RichText::new("Game location").strong().size(17.0).color(HEAD));
            match &self.finals {
                Some(f) => {
                    ui.label(format!("Found: {}", f.display()));
                    let exes = tweaks::finals_exes_in(f);
                    ui.label(RichText::new(format!("Game files used for the GPU and priority settings: {}", exes.iter().map(|e| e.rsplit('\\').next().unwrap_or(e)).collect::<Vec<_>>().join(", "))).small().weak());
                }
                None => {
                    ui.colored_label(AMBER, "THE FINALS was not found automatically. Paste the game folder (or any exe in it):");
                }
            };
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.finals_input).desired_width((ui.available_width() - 260.0).clamp(200.0, 520.0)).hint_text(r"C:\Program Files (x86)\Steam\steamapps\common\THE FINALS"));
                if ui.button("Paste").clicked() {
                    if let Some(t) = crate::clip::get_text() {
                        self.finals_input = t.trim().to_string();
                    }
                }
                if ui.button("Use this").clicked() {
                    match tweaks::finals_folder_from_input(&self.finals_input) {
                        Some(f) => {
                            self.finals_input = f.to_string_lossy().into_owned();
                            self.finals = Some(f);
                            self.refresh();
                            self.say("Game folder saved", true);
                        }
                        None => self.say("No THE FINALS exe files found there", false),
                    }
                }
                if ui.button("Search again").on_hover_text("Reads Steam's own library list, the Windows uninstall entry and common folders on every drive.").clicked() {
                    self.finals = tweaks::find_finals();
                    self.finals_input = self.finals.as_ref().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
                    self.refresh();
                    if self.finals.is_some() {
                        self.say("THE FINALS found", true);
                    } else {
                        self.say("Still not found: paste the folder", false);
                    }
                }
            });


            ui.add_space(10.0);
            ui.label(RichText::new("Ready to play").strong().size(17.0).color(HEAD));
            note(ui, "The anti-cheat needs these, or the game won't start.", "THE FINALS will not start (System Integrity Violation) unless the anti-cheat requirements are met. Embark Help Center, updated 2026-02-16.");
            self.finals_ready(ui, &ctx);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open Core isolation settings").clicked() {
                    open("windowsdefender://coreisolation");
                }
                if ui.button("Check again").clicked() {
                    self.req = tweaks::requirements();
                }
            });
            if self.req.secure_boot == Some(false) {
                ui.colored_label(AMBER, "Secure Boot can only be switched on in your BIOS/UEFI. Floppa Boost never touches the BIOS.");
            }


            self.crash_list(ui);
            ui.add_space(10.0);
            egui::CollapsingHeader::new(RichText::new("Left out on purpose").strong().size(17.0).color(HEAD)).id_salt("left_out").default_open(false).show(ui, |ui| {
                for (name, why) in [
                    ("Memory Integrity / VBS off", "the most common \"FPS tweak\", but THE FINALS requires it ON"),
                    ("Virtual Machine Platform off", "part of Core isolation, which THE FINALS requires"),
                    ("High / Realtime priority, CPU affinity tools", "can starve audio, voice chat and input; tools that change the running game are blocked by the anti-cheat. Only the gentle \"above normal\" option is offered (Boost tab, optional)"),
                    ("bcdedit / HPET / timer resolution tweaks", "change boot settings the new anti-cheat checks (Elytra needs kernel debugging off and driver signing on), no reliable gain"),
                    ("Nagle / TCP tweaks, NetworkThrottlingIndex", "THE FINALS uses UDP, these do nothing for it"),
                    ("Defender, Windows Update or SmartScreen off", "leaves the PC open to attacks and no proven FPS gain; only services and apps that are safe to switch off are offered, each one reversible"),
                    ("NVIDIA Profile Inspector tweaks", "explicitly banned while playing THE FINALS"),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(name).strong());
                        ui.label(RichText::new(format!("- {why}")).weak());
                    });
                }
            });
            ui.add_space(10.0);
            ui.label(RichText::new("Good to know").strong().size(17.0).color(HEAD));
            ui.label("Floppa Boost only changes Windows settings. It does not need to stay open while you play, so close it before starting the game.");
            ui.label("Embark's rules list \"custom overlays\" and overclocking software among third-party tools that can be flagged. Close those before playing THE FINALS.");
        });
    }

    /// THE FINALS > Game settings: the game's own settings file, the Windows boosts for the game, the shader cache reset
    fn finals_tab(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.label(RichText::new("THE FINALS: game settings").strong().size(22.0).color(HEAD));
            self.game_settings(ui);

            ui.add_space(10.0);
            ui.label(RichText::new("Windows settings for THE FINALS").strong().size(17.0).color(HEAD));
            note(ui, "The same switches as the Boost tab's THE FINALS category.", "");
            let members: Vec<usize> = (0..self.tweaks.len()).filter(|&i| self.tweaks[i].category == tweaks::Category::Finals).collect();
            for i in members {
                self.boost_row(ui, i, true);
            }
            ui.add_space(10.0);
            ui.label(RichText::new("Shader cache reset (Embark's stutter fix)").strong().size(17.0).color(HEAD));
            note(ui, "Embark's fix when stutter starts after a driver or game update. Close the game first.", "Embark's help page for stuttering and freezing: with the game closed, delete your graphics driver's shader cache and Windows' DirectX Shader Cache. Use it when stutter starts after a driver or game update. The first match afterwards loads shaders longer, then it's smooth again.");
            let busy = self.shader_job.lock().map(|j| j.is_some() && j.as_ref().is_some_and(|r| r.is_none())).unwrap_or(false);
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(!busy && !self.busy_ui(), egui::Button::new("Clear shader caches")).clicked() {
                    let job = self.shader_job.clone();
                    if let Ok(mut j) = job.lock() {
                        *j = Some(None);
                    }
                    let ctx = ui.ctx().clone();
                    std::thread::spawn(move || {
                        let r = checks::clear_shader_caches();
                        if let Ok(mut j) = job.lock() {
                            *j = Some(Some(r));
                        }
                        ctx.request_repaint();
                    });
                }
                if busy {
                    ui.spinner();
                    ui.label("Clearing...");
                }
            });
            let done = self.shader_job.lock().ok().and_then(|mut j| if matches!(*j, Some(Some(_))) { j.take().flatten() } else { None });
            if let Some(r) = done {
                match r {
                    Ok((bytes, skipped)) => {
                        let mb = bytes as f64 / 1_048_576.0;
                        self.say(format!("Shader caches cleared: {mb:.0} MB{}", if skipped > 0 { format!(", {skipped} files in use skipped") } else { String::new() }), true);
                        tweaks::log_change(&format!("Shader caches cleared ({mb:.0} MB)"));
                    }
                    Err(e) => self.say(format!("Shader caches: {e}"), false),
                }
            }

        });
    }

    /// THE FINALS > Game info: crash reports the game left behind (read only)
    fn crash_list(&mut self, ui: &mut egui::Ui) {
        use crate::crashes;
        if self.crashes.is_none() {
            self.crashes = Some(crashes::scan());
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Recent game crashes").strong().size(17.0).color(HEAD));
        note(ui, "From the game's own crash reports. Nothing is sent anywhere.", "Read from the crash reports THE FINALS saves itself (%LOCALAPPDATA%\\Discovery\\Saved\\Crashes). Useful for a support ticket at Embark: they ask for the time, the game version and the crash folder.");
        let list = self.crashes.clone().unwrap_or_default();
        let off = crashes::utc_offset();
        if list.is_empty() {
            check_row(ui, Some(true), false, "No crash reports found", "");
        } else {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
            let week = list.iter().filter(|c| now - c.unix < 7 * 86_400).count();
            let newest_ver = list[0].version.clone();
            let on_ver = list.iter().filter(|c| c.version == newest_ver).count();
            card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    badge(ui, &format!("{week} in the last 7 days"), if week >= 3 { AMBER } else { BLUE });
                    badge(ui, &format!("{on_ver} on game version {newest_ver}"), BLUE);
                    badge(ui, &format!("{} reports in total", list.len()), Color32::from_rgb(140, 148, 162));
                });
                ui.add_space(4.0);
                let shown = if self.crashes_all { list.len() } else { list.len().min(6) };
                egui::Grid::new("crash_grid").num_columns(3).spacing([18.0, 6.0]).striped(false).show(ui, |ui| {
                    for c in &list[..shown] {
                        ui.label(crashes::local(c.unix, off));
                        ui.label(RichText::new(format!("v{}", c.version)).weak());
                        ui.label(&c.kind).on_hover_text(&c.detail);
                        ui.end_row();
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if list.len() > 6 && ui.small_button(if self.crashes_all { "Show fewer" } else { "Show all" }).clicked() {
                        self.crashes_all = !self.crashes_all;
                    }
                    if ui.small_button("Open crash folder").clicked() {
                        open(&crashes::folder().to_string_lossy());
                    }
                    if ui.small_button("Copy newest for a support ticket").clicked() {
                        let c = &list[0];
                        let text = format!("THE FINALS crash\nTime: {} (UTC{:+})\nGame version: {}\nType: {}\nError: {}\nReport folder: {}", crashes::local(c.unix, off), off / 3600, c.version, c.kind, c.detail, c.folder.display());
                        ui.ctx().copy_text(text);
                        self.say("Newest crash copied: paste it into your ticket at Embark's help center", true);
                    }
                    if ui.small_button("Check again").clicked() {
                        self.crashes = None;
                    }
                });
            });
        }
    }

    /// the "Ready to play" rows (anti-cheat requirements, game found, compressed files, USB drive)
    fn finals_ready(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            let mi_running = self.req.memory_integrity_running;
            let (mi_ok, mi_warn, mi_text, mi_tip) = match (self.req.memory_integrity, mi_running) {
                (_, Some(true)) => (Some(true), false, "Memory Integrity running", ""),
                (true, Some(false)) if self.mi_blocked().is_some() || self.stuck.iter().any(|k| k == "memory_integrity") => (Some(false), true, "Memory Integrity is switched on, but Windows doesn't start it", ""),
                (true, Some(false)) => (Some(false), true, "Memory Integrity is switched on but not running yet", ""),
                (true, None) => (Some(true), false, "Memory Integrity switched on", ""),
                (false, _) => (Some(false), true, "Memory Integrity is off", "Embark's help page (Feb 2026) lists it as required, but your game starts, so it isn't enforced on your PC right now. If you ever get a TFAV024/027 error, turn it on in Core isolation"),
            };
            let mi_note = if self.mi_waiting() { self.mi_note() } else { mi_tip.to_string() };
            check_row(ui, mi_ok, mi_warn, mi_text, &mi_note);
            if mi_ok != Some(true) && ui.small_button("Open Core isolation").clicked() {
                open("windowsdefender://coreisolation");
            }
            if let Some(ts) = self.req.test_signing {
                check_row(ui, Some(!ts), false, if ts { "Driver test-signing mode is ON" } else { "Driver signature enforcement on" }, if ts { "the Elytra anti-cheat needs it off: run \"bcdedit /set testsigning off\" as admin and restart" } else { "" });
            }
            if let Some(kd) = self.req.kernel_debugger {
                check_row(ui, Some(!kd), false, if kd { "Kernel debugging is ON" } else { "Kernel debugging off" }, if kd { "the Elytra anti-cheat needs it off: run \"bcdedit /debug off\" as admin and restart" } else { "" });
            }
            check_row(ui, self.req.secure_boot, false, "Secure Boot on (required if your PC supports it)", "");
            let found = match &self.finals {
                Some(f) => format!("Game found: {}", f.display()),
                None => "Game not found: paste its folder in THE FINALS tab".into(),
            };
            check_row(ui, Some(self.finals.is_some()), false, &found, "");
            let (comp, checked) = self.game_compressed;
            let job = self.decompress_job.lock().map(|j| j.clone()).unwrap_or(None);
            match job {
                Some(None) => {
                    ui.horizontal_wrapped(|ui| {
                        ui.spinner();
                        ui.label("Unpacking THE FINALS' game files (can take several minutes, keep the game closed)...");
                    });
                }
                Some(Some(r)) => {
                    if let Ok(mut j) = self.decompress_job.lock() {
                        *j = None;
                    }
                    match r {
                        Ok(()) => self.say("THE FINALS' files are no longer compressed.", true),
                        Err(e) => self.say(format!("Unpacking failed: {e}"), false),
                    }
                    self.game_compressed = self.finals.as_ref().map(|f| checks::game_files_compressed(f)).unwrap_or((0, 0));
                }
                None if comp > 0 => {
                    check_row(ui, Some(false), false, &format!("{comp} of {checked} THE FINALS game files are compressed"), "the CPU has to unpack them while the map streams in, which causes stutters");
                    if let Some(f) = self.finals.clone() {
                        if ui.add_enabled(!self.busy_ui(), egui::Button::new("Unpack the game files (game closed)")).clicked() {
                            let slot = self.decompress_job.clone();
                            if let Ok(mut j) = slot.lock() {
                                *j = Some(None);
                            }
                            let c = ctx.clone();
                            std::thread::spawn(move || {
                                let r = checks::decompress_game(&f);
                                if let Ok(mut j) = slot.lock() {
                                    *j = Some(Some(r));
                                }
                                c.request_repaint();
                            });
                        }
                    }
                }
                None => {}
            }
            let game_drive = self.finals.as_ref().and_then(|p| p.to_string_lossy().chars().next()).map(|c| c.to_ascii_uppercase());
            if let (Some(gd), Some(sl)) = (game_drive, &self.slow_result) {
                if sl.bus.iter().any(|(l, b)| *l == gd && b.eq_ignore_ascii_case("USB")) {
                    check_row(ui, Some(false), false, &format!("THE FINALS is on an external USB drive ({gd}:)"), "USB drives are slower and can sleep: move the game to an internal SSD (Steam > Properties > Installed Files > Move install folder)");
                }
            }
    }

    /// short names of what keeps THE FINALS from being "ready to play" (Overview summary)
    fn finals_attention(&self) -> Vec<&'static str> {
        let mut v = Vec::new();
        if self.req.memory_integrity_running != Some(true) && !self.req.memory_integrity {
            v.push("Memory Integrity off");
        } else if self.req.memory_integrity_running == Some(false) {
            v.push("Memory Integrity not running");
        }
        if self.req.test_signing == Some(true) {
            v.push("test-signing on");
        }
        if self.req.kernel_debugger == Some(true) {
            v.push("kernel debugging on");
        }
        if self.req.secure_boot == Some(false) {
            v.push("Secure Boot off");
        }
        if self.finals.is_none() {
            v.push("game not found");
        }
        if self.game_compressed.0 > 0 {
            v.push("game files compressed");
        }
        v
    }

    fn gs_load(&mut self) {
        use crate::finals_settings as fs;
        self.gs_loaded = true;
        if fs::auto_unlock() {
            self.say("THE FINALS is closed: its settings file is unlocked again, so the game can save changes from its menu", true);
        }
        self.gs_disk = fs::Ini::load(&fs::path());
        self.gs_edit = self.gs_disk.clone();
        self.gs_comp = Some(fs::comp());
        self.gs_info = fs::file_info();
        self.gs_backup = fs::last_backup();
    }

    fn gs_write(&mut self, ini: crate::finals_settings::Ini, what: &str) {
        match crate::finals_settings::save(&ini) {
            Ok(running) => {
                tweaks::log_change(&format!("THE FINALS settings: {what}"));
                if running {
                    self.say(format!("THE FINALS settings saved ({what}). The game is running: they apply when you start it next time, and the file is locked so the game can't overwrite them when it closes."), true);
                } else {
                    self.say(format!("THE FINALS settings saved ({what}). They apply the next time the game starts."), true);
                }
                self.gs_load();
            }
            Err(e) => self.say(format!("THE FINALS settings not saved: {e}"), false),
        }
    }

    /// THE FINALS tab: the game's own menu settings, edited while the game is closed
    fn game_settings(&mut self, ui: &mut egui::Ui) {
        use crate::finals_settings as fs;
        if !self.gs_loaded {
            self.gs_load();
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Game settings").strong().size(17.0).color(HEAD));
        note(ui, "The game's menu settings. They apply the next time the game starts; a backup is made before every save.", "The same settings as the game's menu, saved in its settings file (GameUserSettings.ini). The game reads this file only when it starts, so changes apply the next time you start it; nothing touches the running game. Saving while the game runs locks the file, so the game can't overwrite your values when it closes. A backup is made before every save. Engine.ini is never changed. Field of View and sensitivity aren't in this file, change those in the game.");
        // where the file is and what state it is in, so it is clear what the game will load
        let (exists, mins, ro) = self.gs_info;
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(format!("File: {}", fs::path().display())).small());
            let age = match mins {
                Some(0) => "less than a minute ago".to_string(),
                Some(m) if m < 120 => format!("{m} min ago"),
                Some(m) => format!("{} h ago", m / 60),
                None => "unknown".into(),
            };
            ui.label(RichText::new(if exists { format!("Found. Last changed {age}. {}", if ro { "Locked (read-only)." } else { "Not locked: the game saves its menu changes here." }) } else { "Not found: start THE FINALS once so it creates the file.".into() }).small().color(if exists { BLUE } else { AMBER }));
            ui.label(RichText::new("The game writes this file when you change settings or close it normally; after a crash its last changes can be missing.").small().weak());
            if exists && ui.small_button("Open folder").clicked() {
                if let Some(dir) = fs::path().parent() {
                    open(&dir.to_string_lossy());
                }
            }
        });
        let locked = self.gs_info.2;
        if locked {
            ui.colored_label(AMBER, "The settings file is locked: changes you make in the game's own menu are NOT saved, and the values shown here are what the game loads at its next start. Unlock it to change settings in the game again. (A lock from saving during a match is removed by itself once the game is closed and you press Reload or open this tab.)");
        }
        let mut lock = locked;
        if ui
            .checkbox(&mut lock, "Lock the settings file (read-only)")
            .on_hover_text("Locked, the game can't overwrite these values when it closes. It also can't save changes you make in its own menu: unlock before changing settings in the game.")
            .changed()
        {
            fs::clear_auto_unlock();
            let r = fs::set_locked(lock);
            self.gs_info = fs::file_info();
            match r {
                Ok(()) => self.say(if lock { "THE FINALS settings file locked" } else { "THE FINALS settings file unlocked: the game can save its menu changes again" }, true),
                Err(e) => self.say(format!("Couldn't change the lock: {e}"), false),
            }
        }
        let Some(mut edit) = self.gs_edit.clone() else {
            ui.colored_label(AMBER, "THE FINALS' settings file wasn't found. Start the game once, then press Reload.");
            if ui.button("Reload").clicked() {
                self.gs_load();
            }
            return;
        };
        let disk = self.gs_disk.clone().unwrap_or_default();
        ui.add_space(4.0);
        ui.label(RichText::new("My comp settings").strong());
        match self.gs_comp.clone() {
            None => {
                ui.label(RichText::new("Not saved yet.").small().weak());
            }
            Some(comp) => {
                let d = fs::diff(&disk, &comp);
                if d.is_empty() {
                    ui.label(RichText::new("The game uses your comp settings right now.").small().color(ACCENT));
                } else {
                    ui.label(RichText::new(format!("{} differ from your comp settings (for example after a patch reset them):", plural(d.len(), "setting", "settings"))).small().color(AMBER));
                    for (l, o, n) in &d {
                        ui.label(RichText::new(format!("{l}: {o} -> {n}")).small());
                    }
                    if !self.gs_confirm_comp {
                        if ui.button(RichText::new("Put my comp settings back").strong()).clicked() {
                            self.gs_confirm_comp = true;
                        }
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            ui.colored_label(AMBER, "Save these values to the game?");
                            if ui.button("Yes").clicked() {
                                self.gs_confirm_comp = false;
                                let mut ini = disk.clone();
                                fs::merge(&mut ini, &comp);
                                self.gs_write(ini, "comp settings put back");
                            }
                            if ui.button("Cancel").clicked() {
                                self.gs_confirm_comp = false;
                            }
                        });
                    }
                }
            }
        }
        if ui.button("Save the game's current settings as my comp settings").clicked() {
            if let Some(d) = &self.gs_disk {
                match fs::save_comp(d) {
                    Ok(()) => {
                        self.gs_comp = Some(d.clone());
                        self.say("Saved as your comp settings", true);
                    }
                    Err(e) => self.say(format!("Couldn't save comp settings: {e}"), false),
                }
            }
        }
        let mut group = "";
        for d in fs::defs() {
            if d.group != group {
                group = d.group;
                ui.add_space(4.0);
                ui.label(RichText::new(group).strong());
            }
            let raw = edit.get(d.section, d.key).unwrap_or_default();
            let mut v = fs::value(&d, &raw).unwrap_or(0.0);
            let before = v;
            ui.horizontal_wrapped(|ui| {
                ui.add_sized([260.0, 18.0], egui::Label::new(d.label));
                match d.kind {
                    fs::Kind::Level => {
                        let names = ["Low", "Medium", "High", "Epic"];
                        let cur = names.get(v as usize).copied().unwrap_or("Custom");
                        egui::ComboBox::from_id_salt(d.key).selected_text(cur).show_ui(ui, |ui| {
                            for (i, n) in names.iter().enumerate() {
                                ui.selectable_value(&mut v, i as f64, *n);
                            }
                        });
                    }
                    fs::Kind::Window => {
                        let names = ["Fullscreen", "Borderless Fullscreen", "Windowed"];
                        let cur = names.get(v as usize).copied().unwrap_or("Custom");
                        egui::ComboBox::from_id_salt(d.key).selected_text(cur).show_ui(ui, |ui| {
                            for (i, n) in names.iter().enumerate() {
                                ui.selectable_value(&mut v, i as f64, *n);
                            }
                        });
                    }
                    fs::Kind::Bool => {
                        let mut on = v != 0.0;
                        if toggle(ui, &mut on).clicked() {
                            v = if on { 1.0 } else { 0.0 };
                        }
                        // not in the file: the game uses its own default, which the file doesn't show
                        ui.label(if raw.is_empty() { "not set (game default)" } else if on { "On" } else { "Off" });
                    }
                    fs::Kind::Number { min, max, float } => {
                        ui.add(egui::DragValue::new(&mut v).range(min..=max).speed(1.0).max_decimals(if float { 2 } else { 0 }));
                    }
                }
            });
            if v != before {
                let s = fs::format(&d, v);
                edit.set(d.section, d.key, &s);
                for a in d.also {
                    edit.set(d.section, a, &s);
                }
            }
        }
        self.gs_edit = Some(edit.clone());
        let pending = fs::diff(&disk, &edit);
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            let label = if pending.is_empty() { "No changes".to_string() } else { format!("Save {} to the game", plural(pending.len(), "change", "changes")) };
            if ui.add_enabled(!pending.is_empty(), egui::Button::new(RichText::new(label).strong()).fill(Color32::from_rgb(52, 60, 76))).clicked() {
                self.gs_write(edit.clone(), &format!("{} changed", plural(pending.len(), "setting", "settings")));
            }
            if !pending.is_empty() && ui.button("Discard changes").clicked() {
                self.gs_edit = self.gs_disk.clone();
            }
            if ui.button("Reload").on_hover_text("Reads the file again, e.g. after changing settings in the game").clicked() {
                self.gs_load();
            }
            if let Some(b) = self.gs_backup.clone() {
                if ui.button("Undo last save").on_hover_text("Puts the settings file from before the last save back").clicked() {
                    if let Some(old) = fs::Ini::load(&b) {
                        self.gs_write(old, "last save undone");
                    }
                }
            }
        });
        if !pending.is_empty() {
            for (l, o, n) in &pending {
                ui.label(RichText::new(format!("{l}: {o} -> {n}")).small().color(BLUE));
            }
        }

    }

    fn allow_updates(&mut self, yes: bool) {
        self.settings.no_auto_update = !yes;
        self.settings.update_answered = true;
        self.settings.save();
        self.auto_update.store(yes, std::sync::atomic::Ordering::SeqCst);
    }

    /// The question at the first start. Until it is answered nothing is looked for and nothing installed.
    fn ask_update_window(&mut self, ctx: &egui::Context) {
        if !self.settings.ask_update() {
            return;
        }
        let mut answer = None;
        egui::Window::new("Allow automatic updates?")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .default_width(520.0)
            .show(ctx, |ui| {
                ui.label("An update replaces this app, and it runs with administrator rights. So nothing is installed unless you allow it.");
                ui.add_space(8.0);
                for (yes, title, text) in [
                    (true, "Yes, update by itself", "Looks at floppaboost.pages.dev at the start and every 30 minutes, and installs new versions."),
                    (false, "No, I decide every time", "It never looks by itself. \"Check for updates\" shows a new version, and you press Install."),
                ] {
                    if ui.add_sized([ui.available_width(), 34.0], egui::Button::new(RichText::new(title).strong()).fill(Color32::from_rgb(52, 60, 76))).clicked() {
                        answer = Some(yes);
                    }
                    ui.label(RichText::new(text).small().weak());
                    ui.add_space(6.0);
                }
                ui.label(RichText::new("You can change this any time at the top of the window.").small().weak());
            });
        if let Some(yes) = answer {
            self.allow_updates(yes);
        }
    }

    /// Background updater, only with the user's yes: checks on start and every 30 minutes (or when "Check for updates" is
    /// pressed). Without automatic updates a newer version is only shown until "Install" is pressed.
    /// A newer version is downloaded, verified and swapped in, then the app restarts by
    /// itself as soon as nothing is running (no cleanup, no restore point).
    fn start_update(&mut self, ctx: &egui::Context) {
        use crate::update::{self, State};
        use std::sync::atomic::Ordering;
        let st = self.upd.clone();
        let busy = self.busy.clone();
        let check_now = self.check_now.clone();
        let c = ctx.clone();
        let auto = self.auto_update.clone();
        let install = self.install.clone();
        std::thread::spawn(move || {
            let mut forced = false;
            loop {
                let set = |s: State| {
                    *st.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = s;
                    c.request_repaint();
                };
                if auto.load(Ordering::SeqCst) || forced {
                    set(State::Checking);
                    match update::check() {
                        Ok(None) => set(State::UpToDate),
                        // exactly the version the user agreed to, or any with automatic updates on
                        Ok(Some(info))
                            if !auto.load(Ordering::SeqCst)
                                && install.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take().as_deref() != Some(info.version.as_str()) =>
                        {
                            set(State::Available(info.version.clone()))
                        }
                        Ok(Some(info)) => {
                            set(State::Downloading(info.version.clone()));
                            match update::download_and_swap(&info) {
                                Ok(()) => {
                                    set(State::Ready(info.version.clone()));
                                    // never restart in the middle of a cleanup or restore point
                                    while busy.load(Ordering::SeqCst) {
                                        std::thread::sleep(Duration::from_secs(2));
                                    }
                                    std::thread::sleep(Duration::from_millis(1500));
                                    update::restart();
                                }
                                Err(e) => set(State::Failed(e)),
                            }
                        }
                        Err(e) => set(State::Failed(format!("could not reach the update server ({e})"))),
                    }
                } else {
                    set(State::Manual);
                }
                forced = false;
                // automatic: wait 30 minutes; off: wait until "Check for updates" or until switched back on
                let was_auto = auto.load(Ordering::SeqCst);
                let mut waited = 0u32;
                loop {
                    std::thread::sleep(Duration::from_secs(2));
                    waited += 2;
                    if check_now.swap(false, Ordering::SeqCst) {
                        forced = true;
                        break;
                    }
                    let now_auto = auto.load(Ordering::SeqCst);
                    if now_auto != was_auto || (now_auto && waited >= 30 * 60) {
                        break;
                    }
                }
            }
        });
    }

    fn start_clean_scan(&mut self, ctx: &egui::Context) {
        if self.clean_scanning {
            return;
        }
        self.clean_scanning = true;
        let cats = self.clean_cats.clone();
        let slot = self.clean_scan.clone();
        let c = ctx.clone();
        std::thread::spawn(move || {
            // every item measured at the same time (the restore point list alone takes a few seconds)
            let r: Vec<crate::clean::Scan> = std::thread::scope(|sc| {
                let hs: Vec<_> = cats.iter().map(|c| sc.spawn(move || crate::clean::scan(c))).collect();
                hs.into_iter()
                    .map(|h| h.join().unwrap_or(crate::clean::Scan { bytes: None, files: 0, newer: 0, note: Some("couldn't be measured".into()) }))
                    .collect()
            });
            *slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(r);
            c.request_repaint();
        });
    }

    /// one Clean up row: tick and name with the size on the right, a short line below, full text on hover
    fn clean_row(&mut self, ui: &mut egui::Ui, i: usize, running: bool) {
        use crate::clean::fmt;
        let c = &self.clean_cats[i];
        let (size, note) = match (&self.clean_sizes, self.clean_scanning) {
            (Some(v), _) => {
                let s = &v[i];
                let mut size = match s.bytes {
                    Some(b) => format!("{} ({})", fmt(b), plural(s.files as usize, "file", "files")),
                    None if s.files > 0 => plural(s.files as usize, "item", "items"),
                    None => "measured while cleaning".into(),
                };
                if s.newer > 0 && s.bytes.is_some() {
                    size.push_str(&format!(", {} newer kept", s.newer));
                }
                (size, s.note.clone())
            }
            (None, true) => ("measuring...".into(), None),
            (None, false) => (String::new(), None),
        };
        let (name, short, desc) = (c.name, c.short, c.desc);
        let mut changed = false;
        card().inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                changed = ui.add_enabled(!running, egui::Checkbox::new(&mut self.clean_sel[i], RichText::new(name).strong())).on_hover_text(desc).changed();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(size).color(BLUE));
                });
            });
            ui.label(RichText::new(short).small().weak()).on_hover_text(desc);
            if let Some(n) = note {
                ui.label(RichText::new(n).small().color(AMBER));
            }
        });
        if changed {
            let id = self.clean_cats[i].id.to_string();
            self.settings.clean_sel.insert(id, self.clean_sel[i]);
            self.settings.save();
        }
    }

    fn clean_tab(&mut self, ui: &mut egui::Ui) {
        use crate::clean::fmt;
        let ctx = ui.ctx().clone();
        if let Some(r) = self.clean_scan.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() {
            self.clean_scanning = false;
            self.clean_sizes = Some(r);
        }
        let (running, finished) = {
            let j = self.clean_job.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            (j.running, j.finished)
        };
        if running {
            ctx.request_repaint_after(Duration::from_millis(500));
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Clean up").strong().size(22.0).color(HEAD));
                if let Some(d) = self.disks.first() {
                    ui.label(RichText::new(format!("Windows drive {}: {:.0} GB free of {:.0} GB", d.letter, d.free_gb, d.total_gb)).weak());
                }
            });
            ui.label("Only junk that Windows itself would also throw away. Files in use are skipped and nothing personal is touched.");
            note(ui, "Never touched: shader caches, Recycle Bin, Downloads and your driver's files.", "Never touched: shader caches (deleting them causes stutter in games while they rebuild), Recycle Bin, Downloads, Windows.old, Prefetch, your graphics driver's files.");
            ui.add_space(6.0);

            // what was found first, biggest first; "nothing found" folded below (still cleaned when ticked:
            // the folders are checked again while cleaning, so files that appeared since are included)
            let n = self.clean_cats.len();
            let bytes = |s: &Self, i: usize| s.clean_sizes.as_ref().and_then(|v| v[i].bytes);
            let found = |s: &Self, i: usize| match &s.clean_sizes {
                None => true,
                Some(v) => v[i].bytes.is_none_or(|b| b > 0),
            };
            let mut big: Vec<usize> = (0..n).filter(|&i| found(self, i)).collect();
            big.sort_by_key(|&i| std::cmp::Reverse(bytes(self, i).unwrap_or(u64::MAX)));
            let empty: Vec<usize> = (0..n).filter(|&i| !found(self, i)).collect();
            for &i in &big {
                self.clean_row(ui, i, running);
            }
            if !empty.is_empty() {
                egui::CollapsingHeader::new(RichText::new(format!("Nothing found right now ({})", empty.len())).weak())
                    .id_salt("clean_empty")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.label(RichText::new("Ticked ones are still checked again while cleaning, so anything that turned up since measuring is included.").small().weak());
                        for &i in &empty {
                            self.clean_row(ui, i, running);
                        }
                    });
            }

            let sel: Vec<usize> = (0..n).filter(|&i| self.clean_sel[i]).collect();
            let total: u64 = sel.iter().filter_map(|&i| bytes(self, i)).sum();
            let unknown = sel.iter().filter(|&&i| self.clean_sizes.is_some() && bytes(self, i).is_none()).count();
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let label = if sel.is_empty() {
                    "Nothing selected".to_string()
                } else if unknown > 0 {
                    format!("Clean {} (+ {} measured while cleaning)", fmt(total), plural(unknown, "item", "items"))
                } else {
                    format!("Clean {}", fmt(total))
                };
                if !self.clean_confirm {
                    if ui.add_enabled(!sel.is_empty() && !running, egui::Button::new(RichText::new(label).strong()).fill(PRIMARY)).clicked() {
                        self.clean_confirm = true;
                    }
                } else {
                    ui.colored_label(AMBER, format!("Delete the selected files now ({})? This can't be undone.", plural(sel.len(), "item", "items")));
                    if ui.button(RichText::new("Yes, clean").strong()).clicked() {
                        self.clean_confirm = false;
                        let mut cats: Vec<crate::clean::Cat> = sel.iter().map(|&i| self.clean_cats[i].clone()).collect();
                        // the slow Windows Update cleanup goes last, so everything quick is done first
                        cats.sort_by_key(|c| matches!(c.how, crate::clean::How::Dism));
                        let job = self.clean_job.clone();
                        let sys = std::env::var("SystemDrive").ok().and_then(|s| s.chars().next()).unwrap_or('C');
                        let before = crate::checks::disk_space(sys).map(|(f, _)| f).unwrap_or(0.0);
                        *job.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = CleanJob { running: true, free_before: before, total: cats.len(), ..Default::default() };
                        let c2 = ctx.clone();
                        std::thread::spawn(move || {
                            for c in cats {
                                job.lock().unwrap_or_else(std::sync::PoisonError::into_inner).current = c.name.to_string();
                                c2.request_repaint();
                                let jp = job.clone();
                                let cp = c2.clone();
                                let name = c.name.to_string();
                                // a crash inside one category must never leave the cleanup "running" forever
                                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                    crate::clean::clean(&c, &mut |p: String| {
                                        if let Ok(mut j) = jp.lock() {
                                            j.current = format!("{name}: {p}");
                                        }
                                        cp.request_repaint();
                                    })
                                }))
                                .unwrap_or_else(|_| crate::clean::Result { freed: 0, skipped: 0, note: "stopped by an internal error, nothing else was changed (please report this)".into() });
                                job.lock().unwrap_or_else(std::sync::PoisonError::into_inner).results.push((c.name.to_string(), r.freed, r.skipped, r.note));
                            }
                            let after = crate::checks::disk_space(sys).map(|(f, _)| f);
                            let mut j = job.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            j.free_after = after;
                            j.running = false;
                            j.finished = true;
                            j.current.clear();
                            c2.request_repaint();
                        });
                    }
                    if ui.button("Cancel").clicked() {
                        self.clean_confirm = false;
                    }
                }
                if ui.add_enabled(!running && !self.clean_scanning, egui::Button::new("Measure again")).clicked() {
                    self.clean_sizes = None;
                    self.start_clean_scan(&ctx);
                }
                if ui.button("Open Windows Storage settings").clicked() {
                    open("ms-settings:storagesense");
                }
            });

            let j = self.clean_job.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if j.running {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::Spinner::new());
                    ui.label(format!("Cleaning: {} ({} of {} done)", j.current, j.results.len(), j.total));
                });
                if j.current.starts_with("Old Windows Update") {
                    ui.label(RichText::new("This one is slow on purpose (Windows checks every update). You can keep using your PC; closing Floppa Boost is safe too.").small().weak());
                }
            }
            if !j.results.is_empty() {
                ui.add_space(6.0);
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let freed: u64 = j.results.iter().map(|r| r.1).sum();
                    ui.label(RichText::new(format!("Freed {}", fmt(freed))).strong().size(17.0).color(HEAD));
                    if let Some(after) = j.free_after {
                        ui.label(format!("Free space on the Windows drive: {:.1} GB before, {:.1} GB after", j.free_before, after));
                    }
                    let mut rows: Vec<&(String, u64, u64, String)> = j.results.iter().collect();
                    rows.sort_by_key(|r| std::cmp::Reverse(r.1));
                    egui::Grid::new("clean_results").striped(true).num_columns(3).show(ui, |ui| {
                        for (name, f, s, _) in &rows {
                            ui.label(name);
                            ui.label(RichText::new(fmt(*f)).color(BLUE));
                            ui.label(RichText::new(if *s > 0 { format!("{s} files in use or protected, left alone") } else { String::new() }).small().weak());
                            ui.end_row();
                        }
                    });
                    let notes: Vec<&(String, u64, u64, String)> = rows.iter().copied().filter(|r| !r.3.is_empty()).collect();
                    if !notes.is_empty() {
                        ui.add_space(4.0);
                        for (name, _, _, note) in notes {
                            ui.label(RichText::new(format!("{name}: {note}")).small().color(AMBER));
                        }
                    }
                });
            }
            drop(j);
            if finished && !running {
                // refresh free space and sizes once after a clean
                let mut j = self.clean_job.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                j.finished = false;
                drop(j);
                self.system_checks(&ctx);
                self.clean_sizes = None;
                self.start_clean_scan(&ctx);
            }
        });
    }

    fn load_bg_services(&mut self, ctx: &egui::Context) {
        if self.bg_loading {
            return;
        }
        self.bg_loading = true;
        let rx = self.bg_rx.clone();
        let ctx = ctx.clone();
        let ours: Vec<String> = self.backup.bg_services.keys().cloned().collect();
        let ours_t: Vec<String> = self.backup.bg_tasks.clone();
        std::thread::spawn(move || {
            let v = startup::services(&ours);
            let t = startup::tasks(&ours_t);
            *rx.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some((v, t));
            ctx.request_repaint();
        });
    }

    fn startup_tab(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let got = self.bg_rx.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        if let Some((v, t)) = got {
            self.bg_services = Some(v);
            self.bg_tasks = t;
            self.bg_loading = false;
        }
        if self.bg_services.is_none() {
            self.load_bg_services(&ctx);
        }
        let mut msg = None;
        let done = self.app_rx.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        if let Some((name, r)) = done {
            self.app_busy = None;
            self.apps = None;
            let title = crate::apps::KNOWN.iter().find(|k| k.name == name).map_or(name, |k| k.title);
            msg = Some(match r {
                Ok(()) => {
                    if !self.backup.removed_apps.iter().any(|n| n == name) {
                        self.backup.removed_apps.push(name.to_string());
                        self.backup.save();
                    }
                    (format!("{title} removed. You can reinstall it from the Microsoft Store any time."), true)
                }
                Err(e) => (format!("{title}: {e}"), false),
            });
        }
        if self.apps.is_none() {
            self.apps = Some(crate::apps::installed());
            // reinstalled from the Store since: no longer "removed by Floppa Boost"
            let before = self.backup.removed_apps.len();
            self.backup.removed_apps.retain(|n| !crate::apps::is_installed(n));
            if self.backup.removed_apps.len() != before {
                self.backup.save();
            }
        }
        let mut reload = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Startup and apps").strong().size(22.0).color(HEAD));
            if ui.button("Refresh").clicked() {
                self.startup = startup::list();
                self.apps = None;
                reload = true;
            }
        });
        note(ui, "What starts with Windows or runs while you play. Switching off deletes nothing.", "Programs that start with Windows or run in the background while you play, and preinstalled apps you can remove. Switching something off works like Task Manager: nothing is deleted.");
        if reload {
            self.load_bg_services(&ctx);
        }
        ui.label(RichText::new("Keep drivers and audio tools (e.g. Realtek, NVIDIA, AMD, your mouse software) on.").weak());
        ui.add_space(6.0);
        // (index in bg_services, switch on?)
        let mut svc_click: Option<(usize, bool)> = None;
        let mut task_click: Option<(usize, bool)> = None;
        let mut app_click: Option<&'static str> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let on_start = self.startup.iter().filter(|a| a.enabled).count();
            egui::CollapsingHeader::new(RichText::new(format!("Apps that start with Windows ({on_start} of {} on)", self.startup.len())).strong().size(17.0).color(HEAD)).id_salt("st_apps").default_open(true).show(ui, |ui| {
            if self.startup.is_empty() {
                ui.label("No startup apps found.");
            }
            for app in &mut self.startup {
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        let mut on = app.enabled;
                        if toggle(ui, &mut on).clicked() {
                            msg = Some(match startup::set_enabled(app, on) {
                                Ok(()) => (format!("{}: {}", app.name, if on { "starts with Windows" } else { "no longer starts with Windows" }), true),
                                Err(e) => (e, false),
                            });
                        }
                        ui.label(RichText::new(&app.name).strong());
                        ui.label(RichText::new(app.source).small().weak());
                    });
                    if let Some((keep, text)) = startup::about(app) {
                        ui.label(RichText::new(text).small().color(if keep { ACCENT } else { BLUE }));
                    }
                    let cmd: String = app.command.chars().take(140).collect();
                    ui.label(RichText::new(cmd).small().weak().monospace());
                });
            }
            });
            ui.add_space(8.0);
            let svc_n = self.bg_services.as_ref().map_or(String::new(), |l| format!(" ({} on)", l.iter().filter(|s| s.auto).count()));
            egui::CollapsingHeader::new(RichText::new(format!("Background services of installed programs{svc_n}")).strong().size(17.0).color(HEAD)).id_salt("st_svc").default_open(true).show(ui, |ui| {
            ui.label("Services of RGB, mainboard, audio and updater programs that run all the time. Off means Manual: the program can still start it when you open it.");
            note(ui, "Windows, drivers, GPU makers, security software and anti-cheat are never listed.", "Switching one off sets it to \"Manual\": it no longer starts with Windows. Nothing is deleted or stopped right now; it takes effect at the next Windows start. Not listed and never changed here: Windows, drivers, AMD, NVIDIA, Intel, Realtek, security software and anti-cheat.");
            ui.add_space(6.0);
            match &self.bg_services {
                None => {
                    ui.label("Reading services ...");
                }
                Some(list) if list.is_empty() => {
                    ui.label("No program services start with Windows.");
                }
                Some(list) => {
                    for (i, s) in list.iter().enumerate() {
                        card().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                let mut on = s.auto;
                                if toggle(ui, &mut on).clicked() {
                                    svc_click = Some((i, on));
                                }
                                ui.label(RichText::new(if s.display.is_empty() { &s.name } else { &s.display }).strong());
                                let who = if s.company.is_empty() { "unknown maker".to_string() } else { s.company.clone() };
                                ui.label(RichText::new(format!("{who}, {}", if s.running { "running now" } else { "not running" })).small().weak());
                            });
                            if let Some((keep, text)) = startup::service_about(s) {
                                ui.label(RichText::new(text).small().color(if keep { ACCENT } else { BLUE }));
                            }
                            let path: String = s.path.chars().take(140).collect();
                            ui.label(RichText::new(path).small().weak().monospace());
                        });
                    }
                }
            }
            });
            ui.add_space(8.0);
            let task_on = self.bg_tasks.iter().filter(|t| t.enabled).count();
            egui::CollapsingHeader::new(RichText::new(format!("Scheduled tasks of installed programs ({task_on} on)")).strong().size(17.0).color(HEAD)).id_salt("st_tasks").default_open(true).show(ui, |ui| {
            ui.label("Updaters and helpers that start at sign-in or on a timer, also while you play. The program itself keeps working when its task is off.");
            note(ui, "Windows' own tasks, drivers, GPU makers, security software and anti-cheat are never listed.", "Task Manager doesn't show these tasks. Switching one off disables the task; the switch turns it back on. Not listed and never changed here: Windows' own tasks, drivers, AMD, NVIDIA, Intel, Realtek, security software and anti-cheat.");
            ui.add_space(6.0);
            if self.bg_services.is_none() {
                ui.label("Reading tasks ...");
            } else if self.bg_tasks.is_empty() {
                ui.label("No program tasks found.");
            }
            for (i, t) in self.bg_tasks.iter().enumerate() {
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        let mut on = t.enabled;
                        if toggle(ui, &mut on).clicked() {
                            task_click = Some((i, on));
                        }
                        ui.label(RichText::new(&t.name).strong());
                        ui.label(RichText::new(format!("runs {}", t.when)).small().weak());
                    });
                    if let Some((keep, text)) = startup::task_about(t) {
                        ui.label(RichText::new(text).small().color(if keep { ACCENT } else { BLUE }));
                    }
                    let a: String = t.action.chars().take(140).collect();
                    ui.label(RichText::new(a).small().weak().monospace());
                });
            }
            });
            ui.add_space(8.0);
            let app_n = self.apps.as_ref().map_or(String::new(), |l| format!(" ({} installed)", l.len()));
            egui::CollapsingHeader::new(RichText::new(format!("Preinstalled apps{app_n}")).strong().size(17.0).color(HEAD)).id_salt("st_preapps").default_open(true).show(ui, |ui| {
            ui.label("Apps many PCs come with that a gaming PC rarely needs. Everything removed here can be installed again.");
            note(ui, "Xbox, Game Bar, Store, Edge and the basic Windows tools are never listed.", "Only the ones installed here are shown. Store apps are removed for your account and can be reinstalled from the Microsoft Store. OneDrive and Office are removed with their own uninstallers and can be downloaded again from Microsoft. Not listed and never removed here: Xbox and Game Bar, Store, Photos, Paint, Notepad, Calculator, Snipping Tool, Media Player, Sticky Notes, Feedback Hub, Edge.");
            ui.add_space(6.0);
            let busy = self.app_busy;
            match &self.apps {
                Some(list) if list.is_empty() => {
                    ui.label("None of these apps are installed.");
                }
                Some(list) => {
                    for a in list {
                        let k = &crate::apps::KNOWN[a.idx];
                        card().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                if busy == Some(k.name) {
                                    ui.add_enabled(false, egui::Button::new("Removing ..."));
                                } else if self.app_confirm == Some(k.name) {
                                    if ui.button(RichText::new("Click again to remove").color(AMBER)).clicked() {
                                        app_click = Some(k.name);
                                    }
                                } else if ui.add_enabled(busy.is_none(), egui::Button::new("Remove")).clicked() {
                                    self.app_confirm = Some(k.name);
                                }
                                ui.label(RichText::new(k.title).strong());
                            });
                            ui.label(RichText::new(k.about).small().color(BLUE));
                        });
                    }
                }
                None => {}
            }
            if !self.backup.removed_apps.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new("Removed by Floppa Boost").strong());
                for name in self.backup.removed_apps.clone() {
                    let title = crate::apps::KNOWN.iter().find(|k| k.name == name).map_or(name.as_str(), |k| k.title);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Reinstall from Store").clicked() {
                            open(&crate::apps::store_link(title));
                        }
                        ui.label(title);
                    });
                }
                ui.label(RichText::new("After reinstalling, press Refresh.").small().weak());
            }
            });
        });
        if let Some(name) = app_click {
            self.app_confirm = None;
            self.app_busy = Some(name);
            let rx = self.app_rx.clone();
            let c = ctx.clone();
            std::thread::spawn(move || {
                let r = crate::apps::remove(name);
                *rx.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some((name, r));
                c.request_repaint();
            });
        }
        if let Some((i, on)) = task_click {
            if let Some(t) = self.bg_tasks.get_mut(i) {
                match startup::set_task_enabled(&t.key, on) {
                    Ok(()) => {
                        t.enabled = on;
                        if on {
                            self.backup.bg_tasks.retain(|k| *k != t.key);
                        } else if !self.backup.bg_tasks.contains(&t.key) {
                            self.backup.bg_tasks.push(t.key.clone());
                        }
                        self.backup.save();
                        msg = Some((format!("{}: {}", t.name, if on { "runs again" } else { "switched off" }), true));
                    }
                    Err(e) => msg = Some((e, false)),
                }
            }
        }
        if let Some((i, on)) = svc_click {
            if let Some(s) = self.bg_services.as_mut().and_then(|l| l.get_mut(i)) {
                let name = s.name.clone();
                let shown = if s.display.is_empty() { s.name.clone() } else { s.display.clone() };
                if on {
                    let mode = self.backup.bg_services.get(&name).cloned().unwrap_or_else(|| "auto".to_string());
                    match startup::set_service_start(&name, &mode) {
                        Ok(()) => {
                            s.auto = true;
                            self.backup.bg_services.remove(&name);
                            self.backup.save();
                            msg = Some((format!("{shown}: starts with Windows again"), true));
                        }
                        Err(e) => msg = Some((e, false)),
                    }
                } else {
                    // remember how it was before changing anything
                    let before = if s.delayed { "delayed-auto" } else { "auto" };
                    self.backup.bg_services.entry(name.clone()).or_insert_with(|| before.to_string());
                    self.backup.save();
                    match startup::set_service_start(&name, "demand") {
                        Ok(()) => {
                            s.auto = false;
                            msg = Some((format!("{shown}: no longer starts with Windows (from the next start)"), true));
                        }
                        Err(e) => {
                            self.backup.bg_services.remove(&name);
                            self.backup.save();
                            msg = Some((e, false));
                        }
                    }
                }
            }
        }
        if let Some((m, ok)) = msg {
            self.say(m, ok);
        }
    }
}

fn origin_color(o: Origin) -> Color32 {
    match o {
        Origin::AlreadyOptimized => ACCENT,
        Origin::ByBoost => BLUE,
        Origin::CanOptimize | Origin::WaitingRestart => AMBER,
        Origin::NotSupported => Color32::GRAY,
    }
}

/// OK / LOW / FIX / N/A row (text labels only, no symbols)
fn check_row(ui: &mut egui::Ui, ok: Option<bool>, warn: bool, text: &str, tip: &str) {
    ui.horizontal_wrapped(|ui| {
        // a coloured dot and a plain word instead of terminal-style tags
        let (t, c) = match (ok, warn) {
            (Some(true), _) => ("Good", ACCENT),
            (Some(false), true) => ("Check", AMBER),
            (Some(false), false) => ("Fix", RED),
            (None, _) => ("Info", Color32::from_rgb(140, 148, 162)),
        };
        let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, ui.text_style_height(&egui::TextStyle::Body)), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 4.0, c);
        ui.add_sized([44.0, ui.text_style_height(&egui::TextStyle::Body)], egui::Label::new(RichText::new(t).small().color(c)));
        ui.label(text);
        if !tip.is_empty() {
            ui.label(RichText::new(tip).small().weak());
        }
    });
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Number cards in rows that always fit the window: as many per row as fit at 170 px, all the same width.
fn stat_grid(ui: &mut egui::Ui, cards: &[(usize, &str, &str, Color32)]) {
    if cards.is_empty() {
        return;
    }
    let gap = ui.spacing().item_spacing.x;
    let per_row = (((ui.available_width() + gap) / (170.0 + gap)).floor() as usize).clamp(1, cards.len());
    for chunk in cards.chunks(per_row) {
        ui.columns(per_row, |cols| {
            for (col_ui, (n, what, sub, col)) in cols.iter_mut().zip(chunk) {
                card().show(col_ui, |ui| {
                    ui.set_width(ui.available_width());
                    // columns are justified layouts, which would also stretch wrapped text word by word
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.label(RichText::new(n.to_string()).size(30.0).strong().color(*col));
                        ui.label(RichText::new(*what).strong());
                        ui.label(RichText::new(*sub).small().weak());
                    });
                });
            }
        });
    }
}

fn open(target: &str) {
    let w: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
    let verb: Vec<u16> = "open\0".encode_utf16().collect();
    unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), w.as_ptr(), std::ptr::null(), std::ptr::null(), 1);
    }
}

/// small outlined label (impact, Recommended, Restart)
fn badge(ui: &mut egui::Ui, text: &str, col: Color32) {
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 34))
        .corner_radius(9.0)
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).small().color(col));
        });
}

/// a tinted message strip (restart needed, update installed, not admin); the full text on hover
fn banner(ui: &mut egui::Ui, col: Color32, text: &str, full: &str) {
    let r = egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 28))
        .stroke(egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 90)))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::symmetric(12, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(text).color(col));
        })
        .response;
    if !full.is_empty() {
        r.on_hover_text(full);
    }
    ui.add_space(2.0);
}

/// a short note; the full explanation shows when the mouse is over it
fn note(ui: &mut egui::Ui, short: &str, full: &str) {
    let r = ui.label(RichText::new(short).small().weak());
    if !full.is_empty() {
        r.on_hover_text(full);
    }
}

/// the first sentence of a boost description (two when the first is only a short lead like "Wi-Fi only.")
fn summary(desc: &str) -> &str {
    let b = desc.as_bytes();
    let mut ends = Vec::new();
    for i in 0..b.len().saturating_sub(2) {
        if b[i] == b'.' && b[i + 1] == b' ' && (b[i + 2].is_ascii_uppercase() || b[i + 2] == b'"') {
            ends.push(i + 1);
        }
    }
    match ends.as_slice() {
        [] => desc,
        [a, rest @ ..] if *a < 30 => rest.first().map_or(desc, |e| &desc[..*e]),
        [a, ..] => &desc[..*a],
    }
}

/// a content card: slightly lighter surface, soft border, rounded
fn card() -> egui::Frame {
    egui::Frame::NONE.fill(CARD).stroke(egui::Stroke::new(1.0, LINE)).corner_radius(10.0).inner_margin(egui::Margin::symmetric(14, 12))
}

/// iOS-style switch, drawn with shapes only (no font glyphs)
fn toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let size = egui::vec2(40.0, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let bg = if *on { PRIMARY } else { Color32::from_rgb(70, 75, 86) };
    let p = ui.painter();
    p.rect_filled(rect, rect.height() / 2.0, bg);
    let r = rect.height() / 2.0 - 3.0;
    let x = egui::lerp((rect.left() + r + 3.0)..=(rect.right() - r - 3.0), t);
    p.circle_filled(egui::pos2(x, rect.center().y), r, Color32::WHITE);
    resp
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        if let Some((t, old, _)) = self.refresh_try {
            if t.elapsed() >= Duration::from_secs(15) {
                // not confirmed (maybe the screen stayed black): go back on our own
                self.refresh_try = None;
                let _ = checks::set_refresh_rate(old, false);
                self.refresh_rate = checks::refresh_rate();
                self.say(format!("Not confirmed in time: back to {old} Hz."), false);
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }
        // Windows' feature list arrived (or changed): check the boosts again
        let wg = tweaks::win_features_generation();
        if wg != self.win_gen && !self.checking {
            self.win_gen = wg;
            self.refresh_async(&ctx);
        }
        if tweaks::win_features_loading() {
            ctx.request_repaint_after(Duration::from_millis(1500));
        }
        let new_state = self.state_rx.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        if let Some(st) = new_state {
            self.state = st;
            self.checking = false;
            self.scanned_at = Instant::now();
            if !self.first_done {
                self.first_done = true;
                let on: Vec<bool> = self.state.iter().map(|s| matches!(s, Status::On | Status::Pending)).collect();
                self.first = FirstScan::load_or_record(&self.tweaks, &on);
            }
            self.update_restart();
        }
        let batch_done = self.batch.lock().unwrap_or_else(std::sync::PoisonError::into_inner).done.take();
        if let Some((b, results, restart)) = batch_done {
            self.backup = b;
            for id in &restart {
                self.restart_state.note_change(id);
            }
            for (name, e) in &results {
                if let Some(t) = self.tweaks.iter().find(|t| t.name == name.as_str()) {
                    if e.is_empty() {
                        self.errors.remove(t.id);
                    } else {
                        self.errors.insert(t.id, e.clone());
                    }
                }
            }
            let fails: Vec<&(String, String)> = results.iter().filter(|r| !r.1.is_empty() && r.0 != "Restore point").collect();
            if fails.is_empty() {
                let n_ok = results.iter().filter(|r| r.1.is_empty() && r.0 != "Restore point").count();
                if self.reverting {
                    if n_ok == 1 {
                        let name = results.iter().find(|r| r.1.is_empty()).map(|r| r.0.clone()).unwrap_or_default();
                        self.say(format!("{name}: back to your original setting"), true);
                    } else {
                        self.say(format!("Done: {} back to your original settings.", plural(n_ok, "boost", "boosts")), true);
                    }
                } else if self.reapplying {
                    self.say(format!("Done: {} applied again.", plural(n_ok, "boost", "boosts")), true);
                } else if n_ok == 1 && results.iter().filter(|r| r.0 != "Restore point").count() == 1 {
                    let name = results.iter().find(|r| r.1.is_empty() && r.0 != "Restore point").map(|r| r.0.clone()).unwrap_or_default();
                    self.say(format!("{name}: on"), true);
                } else {
                    self.say(format!("Done: {} switched on. Your old settings are backed up.", plural(n_ok, "boost", "boosts")), true);
                }
            } else {
                let total = results.iter().filter(|r| r.0 != "Restore point").count();
                let title = format!("{} of {} could not be {}", plural(fails.len(), "boost", "boosts"), total, if self.reverting { "put back" } else { "applied" });
                self.say(format!("{title}. The full list is open."), false);
                let mut items: Vec<(String, String)> = fails.iter().map(|(n, e)| (n.clone(), e.clone())).collect();
                if let Some(rp) = results.iter().find(|r| r.0 == "Restore point" && !r.1.is_empty()) {
                    items.insert(0, rp.clone());
                }
                self.report = Some((title, items));
            }
            self.refresh_async(&ctx);
        }
        {
            let running = self.clean_job.lock().unwrap_or_else(std::sync::PoisonError::into_inner).running || self.batch.lock().unwrap_or_else(std::sync::PoisonError::into_inner).running;
            self.busy.store(running || self.restore_busy, std::sync::atomic::Ordering::SeqCst);
            // keep the UI ticking while waiting for an update restart / checking
            if self.busy_ui() || matches!(*self.upd.lock().unwrap_or_else(std::sync::PoisonError::into_inner), crate::update::State::Checking | crate::update::State::Downloading(_) | crate::update::State::Ready(_)) {
                ctx.request_repaint_after(Duration::from_secs(1));
            }
        }
        if let Some(sl) = self.slow.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() {
            self.slow_busy = false;
            for d in &mut self.disks {
                if let Some((_, m)) = sl.media.iter().find(|(l, _)| *l == d.letter) {
                    d.media = m.clone();
                }
            }
            self.slow_result = Some(sl);
        }
        if self.req.memory_integrity_running.is_none() && self.slow_result.as_ref().and_then(|s| s.hvci_running).is_some() {
            self.req.memory_integrity_running = self.slow_result.as_ref().and_then(|s| s.hvci_running);
            self.update_restart();
        }
        let done = self.restore.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        if let Some(r) = done {
            self.restore_busy = false;
            match r {
                Ok(m) => self.say(m, true),
                Err(e) => self.say(format!("Restore point failed: {e}"), false),
            }
        }

        egui::Panel::left("nav")
            .resizable(false)
            .exact_size(190.0)
            .frame(egui::Frame::NONE.fill(PANEL).inner_margin(egui::Margin::symmetric(12, 0)).stroke(egui::Stroke::new(1.0, LINE)))
            .show(root, |ui| self.nav(ui));
        egui::Panel::top("top").frame(egui::Frame::NONE.fill(BG).inner_margin(egui::Margin { left: 18, right: 18, top: 8, bottom: 6 })).show(root, |ui| {
            self.top(ui);
        });
        egui::Panel::bottom("status").frame(egui::Frame::NONE.fill(PANEL).inner_margin(egui::Margin::symmetric(18, 7)).stroke(egui::Stroke::new(1.0, LINE))).show(root, |ui| {
            match &self.status {
                Some((m, ok, t)) if t.elapsed() < Duration::from_secs(6) => {
                    ui.colored_label(if *ok { ACCENT } else { RED }, m);
                }
                _ if !self.errors.is_empty() => {
                    let n = self.errors.len();
                    if ui.link(RichText::new(format!("{} with a problem: show the list", plural(n, "boost", "boosts"))).color(RED)).clicked() {
                        self.open_problems();
                    }
                }
                _ => {
                    ui.label(RichText::new("Only Windows settings are changed. Your old values are saved in %APPDATA%\\FloppaBoost\\backup.json.").weak());
                }
            }
        });
        self.ask_update_window(&ctx);
        self.confirm_all_window(&ctx);
        self.report_window(&ctx);
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(BG).inner_margin(egui::Margin { left: 18, right: 14, top: 6, bottom: 8 })).show(root, |ui| match self.tab {
            Tab::Overview => self.overview_tab(ui),
            Tab::Boost => {
                ui.label(RichText::new("Boosts").strong().size(22.0).color(HEAD));
                ui.add_space(4.0);
                self.boost_tab(ui)
            }
            Tab::Clean => self.clean_tab(ui),
            Tab::Finals => self.finals_tab(ui),
            Tab::FinalsInfo => self.finals_info_tab(ui),
            Tab::Startup => self.startup_tab(ui),
        });

        if let Some((_, _, t)) = &self.status {
            let left = Duration::from_secs(6).saturating_sub(t.elapsed());
            if left.is_zero() {
                self.status = None;
            } else {
                ctx.request_repaint_after(left);
            }
        }
    }
}
