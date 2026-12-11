// preinstalled apps list (apps.rs)
// @use src/apps.rs package_name
// @use src/apps.rs store_link
#[test] fn names() {
    assert_eq!(package_name("Microsoft.BingNews_4.55.62231.0_x64__8wekyb3d8bbwe"), "Microsoft.BingNews");
    assert_eq!(package_name("MSTeams_25290.205.4069.4894_x64__8wekyb3d8bbwe"), "MSTeams");
    assert_eq!(store_link("Movies & TV"), "ms-windows-store://search/?query=Movies%20%26%20TV");
}
