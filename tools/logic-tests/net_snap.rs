// one shared network snapshot (tweaks.rs): parsing and the per-boost selectors
// @use src/tweaks.rs EeeProp
// @use src/tweaks.rs AdvRow
// @use src/tweaks.rs NicRow
// @use src/tweaks.rs NetSnap
// @use src/tweaks.rs parse_net_snap
// @use src/tweaks.rs adv
// @use src/tweaks.rs is_off_word
// @use src/tweaks.rs reg_for_display
// @use src/tweaks.rs max_valid
// @use src/tweaks.rs eee_select
// @use src/tweaks.rs intmod_select
// @use src/tweaks.rs buffers_select
// @use src/tweaks.rs checksum_select
// @use src/tweaks.rs roam_select
// @use src/tweaks.rs mimo_select
// @use src/tweaks.rs band_select
// @use src/tweaks.rs zero_select
// @use src/tweaks.rs rss_queue_select

const U: char = '\u{1f}';
const R: char = '\u{1e}';

fn p(a: &str, up: u8, wired: u8, wifi: u8, k: &str, d: &str, v: &str, vr: &[&str], vd: &[&str], max: &str) -> String {
    let j = |x: &[&str]| x.join(&R.to_string());
    format!("P{U}{a}{U}{up}{U}{wired}{U}{wifi}{U}{k}{U}{d}{U}{v}{U}{}{U}{}{U}{max}", j(vr), j(vd))
}

fn sample() -> NetSnap {
    let mut out = String::from("\u{feff}");
    out.push_str(&format!("G{U}1\r\n"));
    // Realtek-style wired card, connected
    out.push_str(&(p("Ethernet", 1, 1, 0, "*EEE", "Energy-Efficient Ethernet", "1", &["0", "1"], &["Disabled", "Enabled"], "") + "\n"));
    out.push_str(&(p("Ethernet", 1, 1, 0, "EnableGreenEthernet", "Green Ethernet", "1", &["0", "1"], &["Disabled", "Enabled"], "") + "\n"));
    out.push_str(&(p("Ethernet", 1, 1, 0, "*InterruptModeration", "Interrupt Moderation", "1", &["0", "1"], &["Disabled", "Enabled"], "") + "\n"));
    out.push_str(&(p("Ethernet", 1, 1, 0, "*ReceiveBuffers", "Receive Buffers", "512", &[], &[], "1024") + "\n"));
    out.push_str(&(p("Ethernet", 1, 1, 0, "*TransmitBuffers", "Transmit Buffers", "128", &[], &[], "") + "\n"));
    out.push_str(&(p("Ethernet", 1, 1, 0, "*TCPUDPChecksumOffloadIPv4", "TCP/UDP Checksum Offload (IPv4)", "3", &["0", "1", "2", "3"], &["Disabled", "Tx", "Rx", "Rx & Tx"], "") + "\n"));
    out.push_str(&(p("Ethernet", 1, 1, 0, "*IPChecksumOffloadIPv4", "IPv4 Checksum Offload", "0", &["0", "1", "2"], &["Disabled", "Tx", "Rx"], "") + "\n"));
    out.push_str(&(p("Ethernet", 1, 1, 0, "*FlowControl", "Flow Control", "3", &["0", "1", "2", "3"], &["Disabled", "Tx", "Rx", "Rx & Tx"], "") + "\n"));
    out.push_str(&(p("Ethernet", 1, 1, 0, "*LsoV2IPv4", "Large Send Offload v2 (IPv4)", "1", &["0", "1"], &["Disabled", "Enabled"], "") + "\n"));
    out.push_str(&(p("Ethernet", 1, 1, 0, "*NumRssQueues", "Maximum Number of RSS Queues", "2", &["1", "2", "4"], &["1 Queue", "2 Queues", "4 Queues"], "") + "\n"));
    out.push_str(&(p("Ethernet", 1, 1, 0, "*JumboPacket", "Jumbo Frame", "1514", &["1514", "9014"], &["Disabled", "9KB MTU"], "") + "\n"));
    // second wired card, unplugged: EEE still counts (old rule), the rest only for connected cards
    out.push_str(&(p("Ethernet 2", 0, 1, 0, "*EEE", "Energieeffizientes Ethernet", "1", &["0", "1"], &["Deaktiviert", "Aktiviert"], "") + "\n"));
    out.push_str(&(p("Ethernet 2", 0, 1, 0, "*FlowControl", "Flusssteuerung", "3", &["0", "3"], &["Deaktiviert", "Rx & Tx"], "") + "\n"));
    // German Wi-Fi card, connected
    out.push_str(&(p("WLAN", 1, 0, 1, "RoamAggressiveness", "Roaming-Aggressivität", "3", &["1", "2", "3", "4", "5"], &["1. Niedrigste", "2. Mittel-niedrig", "3. Mittel", "4. Mittel-hoch", "5. Höchste"], "") + "\n"));
    out.push_str(&(p("WLAN", 1, 0, 1, "*LsoV2IPv6", "Large Send Offload V2 (IPv6)", "1", &["1"], &["Aktiviert"], "") + "\n"));
    out.push_str(&format!("N{U}Ethernet{U}1{U}0{U}1{U}Enabled\n"));
    out.push_str(&format!("N{U}WLAN{U}0{U}-{U}-{U}Unsupported\n"));
    out.push_str("WARNUNG: something unrelated\n");
    parse_net_snap(&out)
}

fn keys(v: &[EeeProp]) -> Vec<String> {
    v.iter().map(|p| format!("{}/{}={}>{}", p.adapter, p.keyword, p.value, p.off)).collect()
}

#[test] fn parses_all_lines() {
    let s = sample();
    assert_eq!(s.rss_global, Some(true));
    assert_eq!(s.props.len(), 15);
    assert_eq!(s.nics.len(), 2);
    assert_eq!(s.nics[0].rss, Some(true));
    assert_eq!(s.nics[0].rss_base, Some(0));
    assert_eq!(s.nics[0].rsc, Some(true));
    assert_eq!(s.nics[1].rss_base, None);
    assert_eq!(s.nics[1].pm.as_deref(), Some("Unsupported"));
    assert_eq!(s.props[3].valid, Vec::<String>::new());
    assert_eq!(s.props[0].keyword, "*EEE");
}

#[test] fn eee_includes_unplugged_wired_and_german() {
    assert_eq!(keys(&eee_select(&sample())), vec!["Ethernet/*EEE=1>0", "Ethernet/EnableGreenEthernet=1>0", "Ethernet 2/*EEE=1>0"]);
}

#[test] fn adapter_settings() {
    let s = sample();
    assert_eq!(keys(&intmod_select(&s)), vec!["Ethernet/*InterruptModeration=1>0"]);
    assert_eq!(keys(&buffers_select(&s)), Vec::<String>::new().into_iter().chain(["Ethernet/*ReceiveBuffers=512>1024".to_string()]).collect::<Vec<_>>());
    assert_eq!(keys(&checksum_select(&s)), vec!["Ethernet/*TCPUDPChecksumOffloadIPv4=3>3", "Ethernet/*IPChecksumOffloadIPv4=0>2"]);
    assert_eq!(keys(&zero_select(&s, &["*FlowControl"], true)), vec!["Ethernet/*FlowControl=3>0"]);
    assert_eq!(keys(&zero_select(&s, &["*LsoV1IPv4", "*LsoV2IPv4", "*LsoV2IPv6"], false)), vec!["Ethernet/*LsoV2IPv4=1>0"]);
    assert_eq!(keys(&rss_queue_select(&s)), vec!["Ethernet/*NumRssQueues=2>4"]);
}

#[test] fn roaming_lowest_german() {
    assert_eq!(keys(&roam_select(&sample())), vec!["WLAN/RoamAggressiveness=3>1"]);
}

#[test] fn empty_or_garbage() {
    let s = parse_net_snap("");
    assert!(s.props.is_empty() && s.nics.is_empty() && s.rss_global.is_none());
    let s = parse_net_snap("P\u{1f}too\u{1f}short\n");
    assert!(s.props.is_empty());
}

fn wifi() -> NetSnap {
    let mut out = String::new();
    out.push_str(&(p("Wi-Fi", 1, 0, 1, "MIMOPowerSaveMode", "MIMO power save mode", "3", &["0", "1", "3"], &["No SMPS", "Static SMPS", "Auto SMPS"], "") + "\n"));
    out.push_str(&(p("Wi-Fi", 1, 0, 1, "RoamingPreferredBandType", "Preferred Band", "0", &["0", "1", "2", "3"], &["1. No Preference", "2. Prefer 2.4GHz band", "3. Prefer 5GHz band", "4. Prefer 6GHz band"], "") + "\n"));
    out.push_str(&(p("WLAN 2", 1, 0, 1, "RoamingPreferredBandType", "Bevorzugtes Band", "0", &["0", "1", "2"], &["Keine Bevorzugung", "2,4 GHz bevorzugen", "5 GHz bevorzugen"], "") + "\n"));
    // a wired card with a similar name is never touched
    out.push_str(&(p("Ethernet", 1, 1, 0, "PreferredBand", "Preferred Band", "0", &["0", "2"], &["No Preference", "Prefer 5GHz band"], "") + "\n"));
    parse_net_snap(&out)
}

#[test] fn wifi_mimo_and_band() {
    assert_eq!(keys(&mimo_select(&wifi())), vec!["Wi-Fi/MIMOPowerSaveMode=3>0"]);
    assert_eq!(keys(&band_select(&wifi())), vec!["Wi-Fi/RoamingPreferredBandType=0>3", "WLAN 2/RoamingPreferredBandType=0>2"]);
    assert!(mimo_select(&sample()).is_empty());
    assert!(band_select(&sample()).is_empty());
}
