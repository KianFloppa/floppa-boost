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
