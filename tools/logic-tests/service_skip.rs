// Startup tab: services of drivers, AMD, anti-cheat and security software are never listed (startup.rs)
// @use src/startup.rs SERVICE_SKIP
// @use src/startup.rs SERVICE_SKIP_WORDS
// @use src/startup.rs service_skipped
#[test] fn skips() {
    for h in ["amd external events utility advanced micro devices, inc. c:\\windows\\x.exe", "amdryzenmasterdriverv22 x  c:\\program files\\amd\\ryzenmaster\\bin\\a.exe", "amdfendrsr amd crash defender service  c:\\x\\amdfendrsr.exe", "easyanticheat_eos easyanticheat (epic) epic c:\\program files (x86)\\easyanticheat_eos\\e.exe", "vgc vgc riot c:\\program files\\riot vanguard\\vgc.exe", "ekrn eset service eset c:\\program files\\eset\\ekrn.exe", "x intel(r) management intel corporation c:\\program files\\intel\\x.exe"] { assert!(service_skipped(h), "{h}"); }
}
#[test] fn keeps() {
    for h in ["nahimicservice nahimic service a-volute c:\\windows\\system32\\nahimicservice.exe", "corsairservice corsair service corsair memory, inc. c:\\program files\\corsair\\icue\\amd64\\svc.exe", "researchsvc research tool acme c:\\program files\\acme\\reset\\svc.exe", "armourycrateservice armoury crate service asustek computer inc. c:\\program files\\asus\\armoury crate service\\a.exe", "lightingservice lightingservice asustek c:\\program files (x86)\\lightingservice\\l.exe"] { assert!(!service_skipped(h), "{h}"); }
}
