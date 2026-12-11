//! Preinstalled apps that a gaming PC rarely needs.
//! Only a fixed, curated list is offered. Store apps are removed for the current user only
//! (`Remove-AppxPackage`) and can be reinstalled from the Microsoft Store; OneDrive and Office are
//! normal programs and are removed with their own uninstallers.

use crate::reg::{self, Root};

const REPO: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

pub struct Known {
    /// package name (the part of the package full name before the first '_').
    /// A leading '*' matches any publisher prefix: "*Netflix" = name ends with "Netflix",
    /// "*Instagram*" = name contains "Instagram" (the same app ships under different publisher ids).
    pub name: &'static str,
    pub title: &'static str,
    pub about: &'static str,
}

/// Not in this list on purpose: Xbox apps and Game Bar (gaming), Store, Photos, Paint, Notepad,
/// Calculator, Snipping Tool, Camera, Clock, Media Player, Sticky Notes (local notes would be lost),
/// Feedback Hub (Insider builds need it), Edge and WebView2 (other apps depend on them),
/// language packs and drivers' companion apps.
pub const KNOWN: &[Known] = &[
    Known { name: "OneDrive", title: "OneDrive", about: "Starts with Windows and syncs files in the background. Files already on this PC stay in your OneDrive folder; files kept only online stay in the cloud (onedrive.com). Remove it if you don't use OneDrive." },
    Known { name: "Microsoft.BingNews", title: "News", about: "Microsoft Start news feed. Can show news notifications." },
    Known { name: "Microsoft.BingWeather", title: "Weather", about: "Weather app. Its widget and notifications go with it." },
    Known { name: "Microsoft.BingSearch", title: "Microsoft Bing", about: "Bing search app that Windows installs next to Start search." },
    Known { name: "Clipchamp.Clipchamp", title: "Clipchamp", about: "Microsoft's online video editor. Your own editor and recordings stay." },
    Known { name: "Microsoft.MicrosoftSolitaireCollection", title: "Solitaire Collection", about: "Card games with ads." },
    Known { name: "Microsoft.Todos", title: "Microsoft To Do", about: "To-do list app; lists are kept in your Microsoft account." },
    Known { name: "Microsoft.PowerAutomateDesktop", title: "Power Automate", about: "Office automation tool." },
    Known { name: "Microsoft.GetHelp", title: "Get Help", about: "Microsoft support chat app." },
    Known { name: "Microsoft.Getstarted", title: "Tips", about: "Windows tips app." },
    Known { name: "MicrosoftCorporationII.QuickAssist", title: "Quick Assist", about: "Lets someone else control your PC for remote help. Remove it if you never use it." },
    Known { name: "MicrosoftCorporationII.MicrosoftFamily", title: "Microsoft Family", about: "Family Safety app. Keep it if this PC has parental controls." },
    Known { name: "Microsoft.OutlookForWindows", title: "Outlook (new)", about: "Mail app. Keep it if you read your mail with it." },
    Known { name: "MSTeams", title: "Microsoft Teams", about: "Teams chat app; often starts with Windows." },
    Known { name: "Microsoft.MicrosoftOfficeHub", title: "Microsoft 365 Copilot", about: "Office hub app (links to Office online). Installed Office apps stay." },
    Known { name: "Microsoft.Copilot", title: "Copilot", about: "Microsoft's AI chat app." },
    Known { name: "MicrosoftWindows.CrossDevice", title: "Cross Device Experience Host", about: "Background helper for phone features (\"Mobile devices\" in Task Manager's startup list). Remove it if you never connect a phone to this PC." },
    Known { name: "Microsoft.YourPhone", title: "Phone Link", about: "Connects an Android phone or iPhone. Keep it if you use it." },
    Known { name: "Microsoft.ZuneVideo", title: "Movies & TV", about: "Old video player and store; Media Player plays videos too." },
    Known { name: "Microsoft.WindowsMaps", title: "Maps", about: "Offline maps app, retired by Microsoft." },
    Known { name: "Microsoft.Windows.DevHome", title: "Dev Home", about: "Developer dashboard, retired by Microsoft." },
    Known { name: "Microsoft.MicrosoftJournal", title: "Microsoft Journal", about: "Handwritten notes app for pens. Keep it if you write notes in it." },
    Known { name: "Microsoft.Whiteboard", title: "Microsoft Whiteboard", about: "Drawing board for pens and meetings; boards are kept in your Microsoft account." },
    Known { name: "Office", title: "Microsoft Office", about: "Word, Excel, PowerPoint and Outlook as installed programs, including the Microsoft 365 trial many PCs come with, and its Click-to-Run service that runs in the background. This removes Office itself, also a paid one: keep it if you use Office. Office's own uninstaller opens and asks first. Your documents stay." },
    Known { name: "*SpotifyMusic", title: "Spotify", about: "Promoted app that Windows or the PC maker installed. Starts with Windows. Keep it if you use it." },
    Known { name: "*TikTok", title: "TikTok", about: "Promoted app that Windows or the PC maker installed." },
    Known { name: "*Instagram*", title: "Instagram", about: "Promoted app that Windows or the PC maker installed." },
    Known { name: "*.Facebook", title: "Facebook", about: "Promoted app that Windows or the PC maker installed." },
    Known { name: "Disney.37853FC22B2CE", title: "Disney+", about: "Promoted app that Windows or the PC maker installed. Downloaded episodes are removed with it." },
    Known { name: "*PrimeVideo", title: "Prime Video", about: "Promoted app that Windows or the PC maker installed. Downloaded videos are removed with it." },
    Known { name: "*Netflix", title: "Netflix", about: "Promoted app that Windows or the PC maker installed. Downloaded episodes are removed with it." },
    Known { name: "*LinkedInforWindows", title: "LinkedIn", about: "Promoted app that Windows or the PC maker installed." },
    Known { name: "king.com.CandyCrushSaga", title: "Candy Crush Saga", about: "Promoted game that Windows installed by itself." },
    Known { name: "king.com.CandyCrushSodaSaga", title: "Candy Crush Soda Saga", about: "Promoted game that Windows installed by itself." },
    Known { name: "king.com.CandyCrushFriends", title: "Candy Crush Friends Saga", about: "Promoted game that Windows installed by itself." },
];

pub struct Installed {
    pub idx: usize,
}

/// Package full names registered for this user (registry only, fast).
fn user_packages() -> Vec<String> {
    reg::subkeys(Root::HKCU, REPO)
}

fn package_name(full: &str) -> &str {
    full.split('_').next().unwrap_or(full)
}

fn name_matches(pkg: &str, pattern: &str) -> bool {
    let p = pkg.to_ascii_lowercase();
    let w = pattern.to_ascii_lowercase();
    match w.strip_prefix('*') {
        Some(rest) => match rest.strip_suffix('*') {
            Some(mid) => p.contains(mid),
            None => p.ends_with(rest),
        },
        None => p == w,
    }
}

/// OneDrive is a normal Windows program, not a Store app: its uninstaller is listed under Uninstall
/// (per user, or for all users on some PCs).
const ONEDRIVE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\OneDriveSetup.exe";

fn onedrive_uninstall() -> Option<String> {
    for root in [Root::HKCU, Root::HKLM] {
        if let reg::Val::Str(s) = reg::read(root, ONEDRIVE_KEY, "UninstallString") {
            if !s.trim().is_empty() {
                return Some(s);
            }
        }
    }
    None
}

/// "C:\path with spaces\x.exe" /a /b  ->  ("C:\path with spaces\x.exe", ["/a", "/b"])
fn split_command(cmd: &str) -> (String, Vec<String>) {
    let c = cmd.trim();
    let (exe, rest) = if let Some(r) = c.strip_prefix('"') {
        match r.find('"') {
            Some(i) => (r[..i].to_string(), &r[i + 1..]),
            None => (r.to_string(), ""),
        }
    } else {
        match c.to_ascii_lowercase().find(".exe") {
            Some(i) => (c[..i + 4].to_string(), &c[i + 4..]),
            None => (c.to_string(), ""),
        }
    };
    (exe, rest.split_whitespace().map(String::from).collect())
}

/// Office (Click-to-Run) lists one uninstaller per product, e.g.
/// "C:\...\ClickToRun\OfficeClickToRun.exe" scenario=install scenariosubtype=ARP ... productstoremove=O365HomePremRetail.16_de-de_x-none ...
const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";

fn is_office_uninstaller(cmd: &str) -> bool {
    let c = cmd.to_ascii_lowercase();
    c.contains("officeclicktorun.exe") && c.contains("scenariosubtype=arp") && c.contains("productstoremove=")
}

fn office_uninstallers() -> Vec<String> {
    reg::subkeys(Root::HKLM, UNINSTALL)
        .into_iter()
        .filter_map(|k| match reg::read(Root::HKLM, &format!(r"{UNINSTALL}\{k}"), "UninstallString") {
            reg::Val::Str(s) if is_office_uninstaller(&s) => Some(s),
            _ => None,
        })
        .collect()
}

fn win32_installed(name: &str) -> bool {
    match name {
        "OneDrive" => onedrive_uninstall().is_some(),
        "Office" => !office_uninstallers().is_empty(),
        _ => false,
    }
}

/// Known apps that are installed for this user.
pub fn installed() -> Vec<Installed> {
    let pk = user_packages();
    KNOWN
        .iter()
        .enumerate()
        .filter_map(|(idx, k)| {
            (win32_installed(k.name) || pk.iter().any(|p| name_matches(package_name(p), k.name))).then_some(Installed { idx })
        })
        .collect()
}

pub fn is_installed(name: &str) -> bool {
    win32_installed(name) || user_packages().iter().any(|p| name_matches(package_name(p), name))
}

/// Removes the app for the current user. Only names from KNOWN are accepted.
pub fn remove(name: &str) -> Result<(), String> {
    if !KNOWN.iter().any(|k| k.name == name) {
        return Err("not on the list".into());
    }
    if name == "OneDrive" {
        // "C:\...\OneDriveSetup.exe" /uninstall [/allusers]: start the program Windows lists with its own switches
        let cmd = onedrive_uninstall().ok_or("OneDrive is already gone")?;
        let (exe, args) = split_command(&cmd);
        if !exe.to_ascii_lowercase().ends_with("onedrivesetup.exe") {
            return Err("unexpected uninstaller entry for OneDrive".into());
        }
        let _ = crate::run::run("taskkill.exe", &["/f", "/im", "OneDrive.exe"], 15);
        let argv: Vec<&str> = args.iter().map(String::as_str).collect();
        let o = crate::run::run(&exe, &argv, 300)?;
        if win32_installed(name) {
            return Err(format!("the OneDrive uninstaller didn't finish ({})", o.stderr.lines().next().unwrap_or("no message").trim()));
        }
        return Ok(());
    }
    if name == "Office" {
        // one product after the other; Office's own uninstaller shows its window and asks first
        let cmds = office_uninstallers();
        if cmds.is_empty() {
            return Err("Office is already gone".into());
        }
        for cmd in cmds {
            let (exe, args) = split_command(&cmd);
            if !exe.to_ascii_lowercase().ends_with("officeclicktorun.exe") {
                return Err("unexpected uninstaller entry for Office".into());
            }
            let argv: Vec<&str> = args.iter().map(String::as_str).collect();
            crate::run::run(&exe, &argv, 3600)?;
        }
        if win32_installed(name) {
            return Err("Office's uninstaller is still open or was cancelled. Finish it there, then press Refresh.".into());
        }
        return Ok(());
    }
    let o = crate::run::ps(&format!("Get-AppxPackage -Name '{name}' | Remove-AppxPackage -ErrorAction Stop"), 180)?;
    if is_installed(name) {
        let why = o.stderr.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
        return Err(if why.is_empty() { "Windows didn't remove it (it may be part of Windows on this build)".into() } else { why });
    }
    Ok(())
}

/// Opens the Microsoft Store search for the app, to reinstall it.
pub fn store_link(title: &str) -> String {
    let q: String = title.chars().map(|c| if c == ' ' { "%20".to_string() } else if c == '&' { "%26".to_string() } else { c.to_string() }).collect();
    format!("ms-windows-store://search/?query={q}")
}
