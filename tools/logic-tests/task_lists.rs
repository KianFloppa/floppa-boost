// which boost owns a scheduled task in the shared backup list, and restoring lists (tweaks.rs)
// @use src/tweaks.rs is_office_task
// @use src/tweaks.rs is_extra_task
// @use src/tweaks.rs is_maint_task
// @use src/tweaks.rs is_diag_task
// @use src/tweaks.rs restore_list
#[test] fn diag() { assert!(is_diag_task(r"\Microsoft\Windows\Maps\|MapsUpdateTask")); assert!(is_diag_task(r"\Microsoft\Windows\Application Experience\|MareBackup")); assert!(!is_diag_task(r"\Microsoft\Windows\Application Experience\|ProgramDataUpdater")); assert!(!is_diag_task(r"\Microsoft\Windows\Autochk\|Proxy")); }
#[test] fn keeps_failures() { let mut v = vec![1,2,3,4]; let r = restore_list(&mut v, |x| *x == 4, |x| if *x == 2 { Err("no".into()) } else { Ok(()) }); assert!(r.is_err()); assert_eq!(v, vec![2]); }
#[test] fn all_ok() { let mut v = vec![1,2]; assert!(restore_list(&mut v, |_| false, |_| Ok(())).is_ok()); assert!(v.is_empty()); }
#[test] fn every_task_has_one_owner() {
    // a task key may belong to at most one of the special categories (0.66 audit)
    for k in [r"\Microsoft\Windows\Autochk\|Proxy", r"\Microsoft\Windows\Maps\|MapsUpdateTask", r"\Microsoft\Office\|OfficeTelemetryAgentLogOn2016", r"\Microsoft\Windows\Application Experience\|StartupAppTask", r"\Microsoft\Windows\Power Efficiency Diagnostics\|AnalyzeSystem"] {
        let n = [is_office_task(k), is_extra_task(k), is_maint_task(k), is_diag_task(k)].iter().filter(|x| **x).count();
        assert_eq!(n, 1, "{k}");
    }
}
