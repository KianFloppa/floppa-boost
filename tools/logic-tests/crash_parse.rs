// THE FINALS crash report parsing (crashes.rs); sample lines from a real CrashContext.runtime-xml
use std::path::PathBuf;
// @use src/crashes.rs Crash
// @use src/crashes.rs tag
// @use src/crashes.rs unescape
// @use src/crashes.rs parse
// @use src/crashes.rs local
// @use src/crashes.rs days_from_civil
#[test] fn gpu_crash() {
    let x = "<CrashType>GPUCrash</CrashType><BuildVersion>discovery_9.09.x-CL-1084170</BuildVersion><ErrorMessage>Device-&gt;GetResidencyManager().ExecuteCommandLists( D3DCommandQueue ) failed with error DXGI_ERROR_DEVICE_REMOVED</ErrorMessage><TimeOfCrash>639078036316410000</TimeOfCrash>";
    let c = parse(x, PathBuf::from("x"), 5).unwrap();
    assert_eq!(c.version, "9.09");
    assert_eq!(c.kind, "Graphics device stopped (GPU crash)");
    assert!(c.detail.starts_with("Device->GetResidencyManager"));
    // 639078036316410000 ticks = 2026-02-27 15:40:31 UTC (matches the folder time)
    assert_eq!(local(c.unix, 0), "2026-02-27 15:40");
    assert_eq!(local(c.unix, 3600), "2026-02-27 16:40");
}
#[test] fn access_violation() {
    let x = "<CrashType>Crash</CrashType><BuildVersion>discovery_12.07.x-CL-1200000</BuildVersion><ErrorMessage>Unhandled Exception: EXCEPTION_ACCESS_VIOLATION reading address 0xffffffffffffffff</ErrorMessage><TimeOfCrash>639010000000000000</TimeOfCrash>";
    let c = parse(x, PathBuf::from("x"), 5).unwrap();
    assert_eq!(c.version, "12.07");
    assert_eq!(c.kind, "Game error (access violation)");
}
#[test] fn not_a_report() {
    assert!(parse("<Foo>1</Foo>", PathBuf::new(), 5).is_none());
    // older reports have no TimeOfCrash: the file time is used
    let old = parse("<CrashGUID>UECC-1</CrashGUID><BuildVersion>discovery_8.03.x-CL-926477</BuildVersion><ErrorMessage>Unhandled Exception: EXCEPTION_ACCESS_VIOLATION reading address 0x2c</ErrorMessage>", PathBuf::new(), 1_797_120_000).unwrap();
    assert_eq!(old.unix, 1_797_120_000);
    assert_eq!(old.version, "8.03");
}
#[test] fn civil_roundtrip() {
    assert_eq!(days_from_civil(1970, 1, 1), 0);
    assert_eq!(days_from_civil(2026, 12, 13) * 86_400, 1_797_120_000);
    assert_eq!(local(1_797_120_000, 0), "2026-12-13 00:00");
}
