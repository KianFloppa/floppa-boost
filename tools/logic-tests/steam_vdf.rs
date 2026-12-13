// Steam localconfig.vdf editing for "Steam overlay off for THE FINALS" (steam.rs)
// @use src/steam.rs Tok
// @use src/steam.rs tokens
// @use src/steam.rs Block
// @use src/steam.rs find
// @use src/steam.rs get
// @use src/steam.rs line_start
// @use src/steam.rs set
// @use src/steam.rs has_finals
const FINALS_APP: &str = "2073850";
const SAMPLE: &str = "\"UserLocalConfigStore\"\n{\n\t\"Software\"\n\t{\n\t\t\"Valve\"\n\t\t{\n\t\t\t\"Steam\"\n\t\t\t{\n\t\t\t\t\"apps\"\n\t\t\t\t{\n\t\t\t\t\t\"2073850\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"LaunchOptions\"\t\t\"-high \\\"x\\\"\"\n\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t}\n\t\t}\n\t}\n\t\"apps\"\n\t{\n\t\t\"1905180\"\n\t\t{\n\t\t\t\"OverlayAppEnable\"\t\t\"0\"\n\t\t}\n\t\t\"2073850\"\n\t\t{\n\t\t\t\"UseSteamControllerConfig\"\t\t\"0\"\n\t\t}\n\t}\n}\n";
const P: [&str; 3] = ["UserLocalConfigStore", "apps", "2073850"];
#[test] fn add_and_remove() {
    assert!(has_finals(SAMPLE));
    assert_eq!(get(SAMPLE, &P, "OverlayAppEnable"), None);
    let on = set(SAMPLE, &P, "OverlayAppEnable", Some("0")).unwrap();
    assert_eq!(get(&on, &P, "OverlayAppEnable").as_deref(), Some("0"));
    assert!(on.contains("\t\t\t\"OverlayAppEnable\"\t\t\"0\"\n\t\t}\n\t}\n}"));
    // the other game's value and the nested Software\...\apps\2073850 block are untouched
    assert_eq!(get(&on, &["UserLocalConfigStore", "apps", "1905180"], "OverlayAppEnable").as_deref(), Some("0"));
    assert_eq!(get(&on, &["UserLocalConfigStore", "Software", "Valve", "Steam", "apps", "2073850"], "LaunchOptions").as_deref(), Some("-high \"x\""));
    let back = set(&on, &P, "OverlayAppEnable", None).unwrap();
    assert_eq!(back, SAMPLE);
    let one = set(&on, &P, "OverlayAppEnable", Some("1")).unwrap();
    assert_eq!(get(&one, &P, "OverlayAppEnable").as_deref(), Some("1"));
}
#[test] fn creates_block() {
    let no = SAMPLE.replace("\t\t\"2073850\"\n\t\t{\n\t\t\t\"UseSteamControllerConfig\"\t\t\"0\"\n\t\t}\n", "");
    let on = set(&no, &P, "OverlayAppEnable", Some("0")).unwrap();
    assert_eq!(get(&on, &P, "OverlayAppEnable").as_deref(), Some("0"));
    assert!(on.contains("\t\t\"2073850\"\n\t\t{\n\t\t\t\"OverlayAppEnable\"\t\t\"0\"\n\t\t}\n\t}\n}"));
    assert!(set("\"Other\"\n{\n}\n", &P, "OverlayAppEnable", Some("0")).is_none());
}
