// per-app graphics string merge (tweaks.rs)
// @use src/tweaks.rs dx_parse
// @use src/tweaks.rs dx_merge
#[test] fn keeps_other_app_settings() {
    assert_eq!(dx_merge("", "GpuPreference", "2"), "GpuPreference=2;");
    assert_eq!(dx_merge("AutoHDREnable=1;GpuPreference=1;", "GpuPreference", "2"), "AutoHDREnable=1;GpuPreference=2;");
    assert_eq!(dx_merge("SwapEffectUpgradeEnable=0;", "GpuPreference", "2"), "SwapEffectUpgradeEnable=0;GpuPreference=2;");
    assert_eq!(dx_parse("GpuPreference=2;"), vec![("GpuPreference".to_string(), "2".to_string())]);
}
