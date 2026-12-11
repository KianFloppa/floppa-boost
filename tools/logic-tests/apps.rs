// preinstalled apps list (apps.rs)
// @use src/apps.rs package_name
// @use src/apps.rs store_link
#[test] fn names() {
    assert_eq!(package_name("Microsoft.BingNews_4.55.62231.0_x64__8wekyb3d8bbwe"), "Microsoft.BingNews");
    assert_eq!(package_name("MSTeams_25290.205.4069.4894_x64__8wekyb3d8bbwe"), "MSTeams");
    assert_eq!(store_link("Movies & TV"), "ms-windows-store://search/?query=Movies%20%26%20TV");
}
// @use src/apps.rs split_command
#[test] fn uninstall_command() {
    let (e, a) = split_command(r#""C:\Users\egger\AppData\Local\Microsoft\OneDrive\25.1\OneDriveSetup.exe"  /uninstall "#);
    assert_eq!(e, r"C:\Users\egger\AppData\Local\Microsoft\OneDrive\25.1\OneDriveSetup.exe");
    assert_eq!(a, vec!["/uninstall"]);
    let (e, a) = split_command(r"C:\Program Files\Microsoft OneDrive\25.1\OneDriveSetup.exe /uninstall /allusers");
    assert_eq!(e, r"C:\Program Files\Microsoft OneDrive\25.1\OneDriveSetup.exe");
    assert_eq!(a, vec!["/uninstall", "/allusers"]);
}
// @use src/apps.rs name_matches
#[test] fn promoted_app_patterns() {
    assert!(name_matches("4DF9E0F8.Netflix", "*Netflix"));
    assert!(!name_matches("4DF9E0F8.NetflixBeta", "*Netflix"));
    assert!(name_matches("Facebook.InstagramBeta", "*Instagram*"));
    assert!(name_matches("Facebook.Facebook", "*.Facebook"));
    assert!(!name_matches("Facebook.InstagramBeta", "*.Facebook"));
    assert!(name_matches("BytedancePte.Ltd.TikTok", "*TikTok"));
    assert!(name_matches("microsoft.bingnews", "Microsoft.BingNews"));
    assert!(!name_matches("Microsoft.BingNewsX", "Microsoft.BingNews"));
}
// @use src/apps.rs is_office_uninstaller
#[test] fn office_uninstaller() {
    let c = r#""C:\Program Files\Common Files\Microsoft Shared\ClickToRun\OfficeClickToRun.exe" scenario=install scenariosubtype=ARP sourcetype=None productstoremove=O365HomePremRetail.16_de-de_x-none culture=de-de version.16=16.0"#;
    assert!(is_office_uninstaller(c));
    assert!(!is_office_uninstaller(r#""C:\Program Files\Common Files\Microsoft Shared\ClickToRun\OfficeClickToRun.exe" scenario=Repair"#));
    let (e, a) = split_command(c);
    assert!(e.to_ascii_lowercase().ends_with("officeclicktorun.exe"));
    assert_eq!(a.len(), 6);
}
