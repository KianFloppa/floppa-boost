// per-item refusals and restart tracking; Backup / RestartState are small stand-ins, same_boot is the real one
use std::collections::BTreeMap;
#[derive(Default, Clone)] struct Backup { refused: Vec<String> }
impl Backup {
    fn is_refused(&self, id: &str, item: &str) -> bool { let k = format!("{id}|{item}"); self.refused.iter().any(|r| *r == k) }
    fn refuse(&mut self, id: &str, item: &str) { let k = format!("{id}|{item}"); if !self.refused.contains(&k) { self.refused.push(k); } }
    fn refused_count(&self, id: &str) -> usize { let p = format!("{id}|"); self.refused.iter().filter(|r| r.starts_with(&p)).count() }
    fn clear_refused(&mut self, id: &str) { let p = format!("{id}|"); self.refused.retain(|r| !r.starts_with(&p)); }
    fn save(&self) {}
}
fn apply_each<T>(b: &mut Backup, id: &str, items: Vec<T>, key: impl Fn(&T) -> String, mut f: impl FnMut(&mut Backup, &T) -> Result<(), String>) -> Result<(), String> {
    let mut ok = 0usize; let mut first: Option<String> = None;
    for it in &items { match f(b, it) { Ok(()) => ok += 1, Err(e) => { b.refuse(id, &key(it)); first.get_or_insert(e); } } }
    b.save();
    match first { Some(e) if ok == 0 => Err(e), _ => Ok(()) }
}
// status rules copied from tweaks.rs
fn unsupported(b: &Backup, id: &str, items: &[(String, bool)]) -> bool { !items.is_empty() && items.iter().all(|(k, done)| !*done && b.is_refused(id, k)) }
fn is_on(b: &Backup, id: &str, items: &[(String, bool)]) -> bool { items.iter().filter(|(k, _)| !b.is_refused(id, k)).all(|(_, d)| *d) }

#[test] fn partial_refusal_counts_as_on() {
    let mut b = Backup::default();
    let r = apply_each(&mut b, "eee_off", vec!["eth/*EEE".to_string(), "wifi/*EEE".to_string()], |k| k.clone(), |_, k| if k.starts_with("wifi") { Err("refused".into()) } else { Ok(()) });
    assert!(r.is_ok());
    let items = vec![("eth/*EEE".to_string(), true), ("wifi/*EEE".to_string(), false)];
    assert!(is_on(&b, "eee_off", &items));
    assert!(!unsupported(&b, "eee_off", &items));
    assert_eq!(b.refused_count("eee_off"), 1);
}
#[test] fn all_refused_is_error_then_unsupported() {
    let mut b = Backup::default();
    let r = apply_each(&mut b, "rss_on", vec!["a".to_string()], |k| k.clone(), |_, _| Err("no".into()));
    assert_eq!(r, Err("no".to_string()));
    let items = vec![("a".to_string(), false)];
    assert!(unsupported(&b, "rss_on", &items));
    b.clear_refused("rss_on");
    assert!(!unsupported(&b, "rss_on", &items));
    assert!(!is_on(&b, "rss_on", &items));
}
#[test] fn refusal_ids_dont_mix() {
    let mut b = Backup::default();
    b.refuse("tasks_a", "\\Microsoft\\Windows\\X\\|T");
    assert!(!b.is_refused("tasks_ab", "\\Microsoft\\Windows\\X\\|T"));
    assert_eq!(b.refused_count("tasks_ab"), 0);
}

// RestartState logic with an injected boot time
// @use src/tweaks.rs same_boot
#[derive(Default)] struct RS { changed: BTreeMap<String, u64>, pending_seen: BTreeMap<String, u64> }
impl RS {
    fn changed_now(&self, now: u64) -> Vec<String> { self.changed.iter().filter(|(_, e)| same_boot(**e, now)).map(|(k, _)| k.clone()).collect() }
    fn update_pending(&mut self, keys: &[String], now: u64) -> Vec<String> {
        self.pending_seen.retain(|k, _| keys.contains(k));
        for k in keys { self.pending_seen.entry(k.clone()).or_insert(now); }
        self.changed.retain(|_, e| same_boot(*e, now));
        keys.iter().filter(|k| self.pending_seen.get(*k).map_or(false, |e| !same_boot(*e, now))).cloned().collect()
    }
}
#[test] fn pending_becomes_stuck_only_after_real_restart() {
    let mut r = RS::default();
    let k = vec!["memory_integrity".to_string()];
    assert!(r.update_pending(&k, 1_000_000).is_empty());
    // same Windows start (clock drift of 2 min): not stuck
    assert!(r.update_pending(&k, 1_000_120).is_empty());
    // after a real restart, still pending: stuck
    assert_eq!(r.update_pending(&k, 1_090_000), k);
    // fixed: forgotten
    assert!(r.update_pending(&[], 1_090_000).is_empty());
    assert!(r.pending_seen.is_empty());
}
#[test] fn changes_expire_after_restart() {
    let mut r = RS::default();
    r.changed.insert("fast_startup_off".into(), 1_000_000);
    assert_eq!(r.changed_now(1_000_000), vec!["fast_startup_off".to_string()]);
    r.update_pending(&[], 1_200_000);
    assert!(r.changed_now(1_200_000).is_empty());
    assert!(r.changed.is_empty());
}
