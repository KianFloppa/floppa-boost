// DISM progress text parsing (clean.rs): German umlauts arrive as 3-byte replacement characters
// @use src/clean.rs keep_tail
// @use src/clean.rs last_percent
#[test] fn german_umlaut_tail() { let mut t = String::new(); for _ in 0..150 { t.push('\u{fffd}'); } t.push_str("[=====  42.0%  ]"); for n in 190..215 { let k = keep_tail(&t, n); assert!(k.ends_with("]")); } }
#[test] fn pct() { assert_eq!(last_percent("[===  42.0%  ]"), Some(42.0)); assert_eq!(last_percent("[== 7,5 %"), Some(7.5)); assert_eq!(last_percent("x\u{fffd}100.0%"), Some(100.0)); assert_eq!(last_percent("12,3\u{a0}%"), Some(12.3)); assert_eq!(last_percent("no percent"), None); assert_eq!(last_percent("f\u{fc}r %"), None); }
