//! Preinstalled Microsoft Store apps that a gaming PC rarely needs.
//! Only a fixed, curated list is offered; everything is removed for the current user only
//! (`Remove-AppxPackage`) and can be reinstalled from the Microsoft Store.

use crate::reg::{self, Root};

const REPO: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

pub struct Known {
    /// package name (the part of the package full name before the first '_')
    pub name: &'static str,
    pub title: &'static str,
    pub about: &'static str,
}

/// Not in this list on purpose: Xbox apps and Game Bar (gaming), Store, Photos, Paint, Notepad,
/// Calculator, Snipping Tool, Camera, Clock, Media Player, Sticky Notes (local notes would be lost),
/// Feedback Hub (Insider builds need it), Edge and WebView2 (other apps depend on them),
/// language packs and drivers' companion apps.
pub const KNOWN: &[Known] = &[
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

/// Known apps that are installed for this user.
pub fn installed() -> Vec<Installed> {
    let pk = user_packages();
    KNOWN
        .iter()
        .enumerate()
        .filter_map(|(idx, k)| {
            pk.iter().any(|p| package_name(p).eq_ignore_ascii_case(k.name)).then_some(Installed { idx })
        })
        .collect()
}

pub fn is_installed(name: &str) -> bool {
    user_packages().iter().any(|p| package_name(p).eq_ignore_ascii_case(name))
}

/// Removes the app for the current user. Only names from KNOWN are accepted.
pub fn remove(name: &str) -> Result<(), String> {
    if !KNOWN.iter().any(|k| k.name == name) {
        return Err("not on the list".into());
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
