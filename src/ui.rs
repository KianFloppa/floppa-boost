use crate::startup::{self, StartupApp};
use crate::tweaks::{self, Backup, FirstScan, Impact, Origin, Tweak};
use eframe::egui::{self, Color32, RichText};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const ACCENT: Color32 = Color32::from_rgb(0, 220, 90);
const RED: Color32 = Color32::from_rgb(230, 80, 70);
const AMBER: Color32 = Color32::from_rgb(235, 180, 60);

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Overview,
    Boost,
    Finals,
    Startup,
}

pub struct App {
    tab: Tab,
    tweaks: Vec<Tweak>,
    state: Vec<bool>,
    backup: Backup,
    finals: Option<String>,
    finals_input: String,
    req: tweaks::Requirements,
    startup: Vec<StartupApp>,
    restart_needed: bool,
    status: Option<(String, bool, Instant)>,
    restore: Arc<Mutex<Option<Result<String, String>>>>,
    restore_busy: bool,
    admin: bool,
    first: FirstScan,
    win: tweaks::WindowsInfo,
    scanned_at: Instant,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut v = egui::Visuals::dark();
        v.selection.bg_fill = Color32::from_rgb(0, 120, 50);
        cc.egui_ctx.set_visuals(v);
        let finals = tweaks::find_finals();
        let mut app = Self {
            tab: Tab::Overview,
            tweaks: tweaks::all(),
            state: vec![],
            backup: Backup::load(),
            finals_input: finals.clone().unwrap_or_default(),
            finals,
            req: tweaks::requirements(),
            startup: startup::list(),
            restart_needed: false,
            status: None,
            restore: Arc::new(Mutex::new(None)),
            restore_busy: false,
            admin: unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 },
            first: FirstScan::default(),
            win: tweaks::windows_info(),
            scanned_at: Instant::now(),
        };
        app.refresh();
        app.first = FirstScan::load_or_record(&app.tweaks, &app.state);
        app
    }

    fn refresh(&mut self) {
        self.state = self.tweaks.iter().map(|t| tweaks::is_on(t, &self.backup, &self.finals)).collect();
        self.scanned_at = Instant::now();
    }

    fn origin(&self, i: usize) -> Origin {
        tweaks::origin(&self.tweaks[i], self.state[i], &self.backup)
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
            Origin::ByBoost => "Optimized by Floppa Boost (your old value is backed up)".into(),
            Origin::CanOptimize => "Can be optimized".into(),
        }
    }

    fn optimize_rest(&mut self) {
        let todo: Vec<usize> = (0..self.tweaks.len()).filter(|&i| self.tweaks[i].recommended && !self.state[i]).collect();
        let mut fails = 0;
        for i in todo {
            self.set(i, true);
            if !self.state[i] {
                fails += 1;
            }
        }
        if fails == 0 {
            self.say("All recommended tweaks are on. Your old settings are backed up.", true);
        } else {
            self.say(format!("{fails} tweak(s) could not be applied, see the status line"), false);
        }
    }

    fn overview_tab(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.label(RichText::new("System check").strong().size(20.0).color(ACCENT));
            ui.label(RichText::new(format!("{}   |   first scan {}   |   checked {} s ago", self.win.version, self.first.date, self.scanned_at.elapsed().as_secs())).weak());
            ui.add_space(6.0);

            let n = self.tweaks.len();
            let already = (0..n).filter(|&i| self.origin(i) == Origin::AlreadyOptimized).count();
            let by_boost = (0..n).filter(|&i| self.origin(i) == Origin::ByBoost).count();
            let open: Vec<usize> = (0..n).filter(|&i| self.origin(i) == Origin::CanOptimize).collect();

            ui.horizontal(|ui| {
                stat(ui, already, "already optimized", "before Floppa Boost / by you", ACCENT);
                stat(ui, by_boost, "optimized by Floppa Boost", "old values backed up", Color32::from_rgb(120, 200, 255));
                stat(ui, open.len(), "can be optimized", "see below", if open.is_empty() { Color32::GRAY } else { AMBER });
            });
            ui.add_space(4.0);
            let frac = (already + by_boost) as f32 / n.max(1) as f32;
            ui.add(egui::ProgressBar::new(frac).text(format!("{} of {} Windows gaming settings optimized", already + by_boost, n)).fill(Color32::from_rgb(0, 140, 60)));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let rec = open.iter().filter(|&&i| self.tweaks[i].recommended).count();
                if ui.add_enabled(rec > 0, egui::Button::new(RichText::new(format!("Optimize the rest ({rec})")).strong()).fill(Color32::from_rgb(0, 110, 50))).clicked() {
                    self.optimize_rest();
                }
                if ui.button("Scan again").clicked() {
                    self.refresh();
                    self.req = tweaks::requirements();
                    self.startup = startup::list();
                    self.say("Scan finished", true);
                }
            });

            ui.add_space(10.0);
            for (title, which, col) in [
                ("Can be optimized", Origin::CanOptimize, AMBER),
                ("Already optimized before Floppa Boost", Origin::AlreadyOptimized, ACCENT),
                ("Optimized by Floppa Boost", Origin::ByBoost, Color32::from_rgb(120, 200, 255)),
            ] {
                let items: Vec<usize> = (0..n).filter(|&i| self.origin(i) == which).collect();
                if items.is_empty() {
                    continue;
                }
                ui.label(RichText::new(format!("{title} ({})", items.len())).strong().size(16.0).color(col));
                for i in items {
                    let note = self.origin_note(i);
                    let mut go = false;
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(self.tweaks[i].name).strong());
                            if which == Origin::CanOptimize {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("Optimize").clicked() {
                                        go = true;
                                    }
                                });
                            }
                        });
                        ui.label(RichText::new(note).small().color(col));
                    });
                    if go {
                        self.set(i, true);
                    }
                }
                ui.add_space(8.0);
            }

            ui.label(RichText::new("THE FINALS ready?").strong().size(16.0).color(ACCENT));
            let check = |ui: &mut egui::Ui, ok: Option<bool>, text: &str| {
                ui.horizontal(|ui| {
                    let (t, c) = match ok {
                        Some(true) => ("OK ", ACCENT),
                        Some(false) => ("FIX", RED),
                        None => ("N/A", Color32::GRAY),
                    };
                    ui.label(RichText::new(t).strong().monospace().color(c));
                    ui.label(text);
                });
            };
            check(ui, Some(self.req.memory_integrity), "Memory Integrity on (required by the anti-cheat)");
            check(ui, self.req.secure_boot, "Secure Boot on (required if your PC supports it)");
            check(ui, Some(self.finals.is_some()), "Game found (for the GPU setting)");
            let on_startup = self.startup.iter().filter(|a| a.enabled).count();
            ui.horizontal(|ui| {
                ui.label(RichText::new("   ").monospace());
                ui.label(format!("{on_startup} apps start with Windows"));
                if ui.small_button("Manage startup apps").clicked() {
                    self.tab = Tab::Startup;
                }
            });
        });
    }

    fn say(&mut self, msg: impl Into<String>, ok: bool) {
        self.status = Some((msg.into(), ok, Instant::now()));
    }

    fn set(&mut self, i: usize, on: bool) {
        let t = &self.tweaks[i];
        let r = if on { tweaks::apply(t, &mut self.backup, &self.finals) } else { tweaks::revert(t, &mut self.backup, &self.finals) };
        match r {
            Ok(()) => {
                if t.restart {
                    self.restart_needed = true;
                }
                let msg = format!("{}: {}", t.name, if on { "on" } else { "back to your original setting" });
                self.say(msg, true);
            }
            Err(e) => {
                let msg = format!("{}: {e}", t.name);
                self.say(msg, false);
            }
        }
        self.state[i] = tweaks::is_on(&self.tweaks[i], &self.backup, &self.finals);
    }

    fn top(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("FLOPPA BOOST").strong().size(20.0).color(ACCENT));
            ui.label(RichText::new(format!("v{}", crate::VERSION)).weak());
            ui.add_space(12.0);
            for (t, name) in [(Tab::Overview, "Overview"), (Tab::Boost, "Boost"), (Tab::Finals, "THE FINALS"), (Tab::Startup, "Startup apps")] {
                if ui.selectable_label(self.tab == t, RichText::new(name).size(15.0)).clicked() {
                    self.tab = t;
                    if t == Tab::Startup {
                        self.startup = startup::list();
                    }
                    if t == Tab::Finals || t == Tab::Overview {
                        self.req = tweaks::requirements();
                    }
                }
            }
        });
        if !self.admin {
            ui.colored_label(RED, "Not running as administrator: system-wide tweaks will fail. Right-click FloppaBoost.exe > Run as administrator.");
        }
        if self.restart_needed {
            ui.colored_label(AMBER, "Restart your PC to finish some changes.");
        }
    }

    fn boost_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let todo: Vec<usize> = (0..self.tweaks.len()).filter(|&i| self.tweaks[i].recommended && !self.state[i]).collect();
            let label = if todo.is_empty() { "All recommended tweaks are on".to_string() } else { format!("Apply all recommended ({})", todo.len()) };
            if ui.add_enabled(!todo.is_empty(), egui::Button::new(RichText::new(label).strong()).fill(Color32::from_rgb(0, 110, 50))).clicked() {
                self.optimize_rest();
            }
            let rp = if self.restore_busy { "Creating restore point..." } else { "Create restore point" };
            if ui.add_enabled(!self.restore_busy, egui::Button::new(rp)).clicked() {
                self.restore_busy = true;
                let slot = self.restore.clone();
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let r = tweaks::create_restore_point();
                    *slot.lock().unwrap() = Some(r);
                    ctx.request_repaint();
                });
            }
            let any = (0..self.tweaks.len()).any(|i| self.backup.has(self.tweaks[i].id));
            if ui.add_enabled(any, egui::Button::new("Revert everything")).clicked() {
                for i in 0..self.tweaks.len() {
                    if self.backup.has(self.tweaks[i].id) {
                        self.set(i, false);
                    }
                }
                self.say("Everything is back to your original settings.", true);
            }
        });
        ui.label(RichText::new("Make a restore point first if you want an extra safety net. Every switch can be turned back off to restore your exact old value.").weak());
        ui.add_space(6.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            let cats = [tweaks::Category::Gaming, tweaks::Category::Power, tweaks::Category::Input, tweaks::Category::Network];
            for cat in cats {
                ui.label(RichText::new(cat.title()).strong().size(16.0).color(ACCENT));
                for i in 0..self.tweaks.len() {
                    if self.tweaks[i].category != cat {
                        continue;
                    }
                    let mut flip = None;
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let t = &self.tweaks[i];
                        ui.horizontal(|ui| {
                            let mut on = self.state[i];
                            if toggle(ui, &mut on).clicked() {
                                flip = Some(on);
                            }
                            ui.label(RichText::new(t.name).strong().size(15.0));
                            let (txt, col) = match t.impact {
                                Impact::High => ("High impact", ACCENT),
                                Impact::Medium => ("Medium impact", Color32::from_rgb(120, 200, 255)),
                                Impact::Low => ("Small impact", Color32::GRAY),
                            };
                            ui.label(RichText::new(txt).small().color(col));
                            if t.restart {
                                ui.label(RichText::new("Restart").small().color(AMBER));
                            }
                            if t.recommended {
                                ui.label(RichText::new("Recommended").small().weak());
                            }
                        });
                        let col = match self.origin(i) {
                            Origin::AlreadyOptimized => ACCENT,
                            Origin::ByBoost => Color32::from_rgb(120, 200, 255),
                            Origin::CanOptimize => AMBER,
                        };
                        ui.label(RichText::new(self.origin_note(i)).small().color(col));
                        ui.label(t.desc);
                    });
                    if let Some(on) = flip {
                        self.set(i, on);
                    }
                }
                ui.add_space(8.0);
            }
        });
    }

    fn finals_tab(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.label(RichText::new("Game location").strong().size(16.0).color(ACCENT));
            match &self.finals {
                Some(p) => ui.label(format!("Found: {p}")),
                None => ui.colored_label(AMBER, "THE FINALS was not found automatically (Steam). Paste the path to Discovery.exe:"),
            };
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.finals_input).desired_width(520.0).hint_text(r"...\THE FINALS\Discovery\Binaries\Win64\Discovery.exe"));
                if ui.button("Use this path").clicked() {
                    let p = self.finals_input.trim().trim_matches('"').to_string();
                    if std::path::Path::new(&p).is_file() {
                        self.finals = Some(p);
                        self.refresh();
                        self.say("Game path saved", true);
                    } else {
                        self.say("That file does not exist", false);
                    }
                }
                if ui.button("Search again").clicked() {
                    self.finals = tweaks::find_finals();
                    self.finals_input = self.finals.clone().unwrap_or_default();
                    self.refresh();
                }
            });

            ui.add_space(10.0);
            ui.label(RichText::new("Anti-cheat requirements").strong().size(16.0).color(ACCENT));
            ui.label("THE FINALS will not start (System Integrity Violation) unless these are on. Embark Help Center, updated 2026-02-16.");
            let row = |ui: &mut egui::Ui, name: &str, ok: Option<bool>, note: &str| {
                ui.horizontal(|ui| {
                    let (t, c) = match ok {
                        Some(true) => ("ON", ACCENT),
                        Some(false) => ("OFF", RED),
                        None => ("NOT SUPPORTED", Color32::GRAY),
                    };
                    ui.label(RichText::new(t).strong().color(c).monospace());
                    ui.label(RichText::new(name).strong());
                    ui.label(RichText::new(note).weak());
                });
            };
            row(ui, "Memory Integrity (Core isolation)", Some(self.req.memory_integrity), "required");
            row(ui, "Secure Boot", self.req.secure_boot, "required if your PC supports it");
            ui.horizontal(|ui| {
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

            ui.add_space(10.0);
            ui.label(RichText::new("Left out on purpose").strong().size(16.0).color(ACCENT));
            for (name, why) in [
                ("Memory Integrity / VBS off", "the most common \"FPS tweak\", but THE FINALS requires it ON"),
                ("Virtual Machine Platform off", "part of Core isolation, which THE FINALS requires"),
                ("Game process priority / CPU affinity hacks", "touch the game process; anti-cheat lists tools that interfere with the game"),
                ("Nagle / TCP tweaks, NetworkThrottlingIndex", "THE FINALS uses UDP, these do nothing for it"),
                ("Debloat, services off, Defender off", "risky, can break Windows Update or the anti-cheat, no proven FPS gain"),
                ("NVIDIA Profile Inspector tweaks", "explicitly banned while playing THE FINALS"),
            ] {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(name).strong());
                    ui.label(RichText::new(format!("- {why}")).weak());
                });
            }
            ui.add_space(10.0);
            ui.label(RichText::new("Good to know").strong().size(16.0).color(ACCENT));
            ui.label("Floppa Boost only changes Windows settings. It does not need to stay open while you play, so close it before starting the game.");
            ui.label("Embark's rules list \"custom overlays\" among third-party tools that can be flagged. Quit Floppa Crosshair (and similar overlays) before playing THE FINALS.");
        });
    }

    fn startup_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Apps that start with Windows and run in the background while you play. Switching one off works exactly like Task Manager: nothing is deleted.");
            if ui.button("Refresh").clicked() {
                self.startup = startup::list();
            }
        });
        ui.label(RichText::new("Keep drivers and audio tools (e.g. Realtek, NVIDIA, AMD, your mouse software) on.").weak());
        ui.add_space(6.0);
        let mut msg = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            if self.startup.is_empty() {
                ui.label("No startup apps found.");
            }
            for app in &mut self.startup {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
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
                    let cmd: String = app.command.chars().take(140).collect();
                    ui.label(RichText::new(cmd).small().weak().monospace());
                });
            }
        });
        if let Some((m, ok)) = msg {
            self.say(m, ok);
        }
    }
}

fn stat(ui: &mut egui::Ui, n: usize, what: &str, sub: &str, col: Color32) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(200.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(n.to_string()).size(30.0).strong().color(col));
            ui.label(RichText::new(what).strong());
            ui.label(RichText::new(sub).small().weak());
        });
    });
}

fn open(target: &str) {
    let w: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
    let verb: Vec<u16> = "open\0".encode_utf16().collect();
    unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), w.as_ptr(), std::ptr::null(), std::ptr::null(), 1);
    }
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
    let bg = if *on { Color32::from_rgb(0, 160, 70) } else { Color32::from_gray(70) };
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
        let done = self.restore.lock().unwrap().take();
        if let Some(r) = done {
            self.restore_busy = false;
            match r {
                Ok(m) => self.say(m, true),
                Err(e) => self.say(format!("Restore point failed: {e}"), false),
            }
        }

        egui::Panel::top("top").show(root, |ui| {
            ui.add_space(4.0);
            self.top(ui);
            ui.add_space(4.0);
        });
        egui::Panel::bottom("status").show(root, |ui| {
            match &self.status {
                Some((m, ok, t)) if t.elapsed() < Duration::from_secs(6) => {
                    ui.colored_label(if *ok { ACCENT } else { RED }, m);
                }
                _ => {
                    ui.label(RichText::new("Only Windows settings are changed. Your old values are saved in %APPDATA%\\FloppaBoost\\backup.json.").weak());
                }
            }
        });
        egui::CentralPanel::default().show(root, |ui| match self.tab {
            Tab::Overview => self.overview_tab(ui),
            Tab::Boost => self.boost_tab(ui),
            Tab::Finals => self.finals_tab(ui),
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
