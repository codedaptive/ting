// codechi:test zit
use std::collections::HashMap;
use std::path::Path;

use super::{watch_disabled_reason, WatchProbe};

fn probe(env: &[(&str, &str)], is_wsl: bool) -> WatchProbe {
    let env: HashMap<String, String> = env.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    WatchProbe { env: Some(env), is_wsl: Some(is_wsl) }
}

#[test]
fn no_watch_disables_and_wins_over_force_watch() {
    let reason = watch_disabled_reason(Path::new("/home/u/p"), &probe(&[("CCTING_NO_WATCH", "1")], false));
    assert_eq!(reason.as_deref(), Some("CCTING_NO_WATCH=1 is set"));
    let both = probe(&[("CCTING_NO_WATCH", "1"), ("CCTING_FORCE_WATCH", "1")], true);
    assert!(watch_disabled_reason(Path::new("/mnt/c/p"), &both).unwrap().contains("CCTING_NO_WATCH"));
}

#[test]
fn auto_disables_on_a_wsl_windows_drive_only() {
    let reason = watch_disabled_reason(Path::new("/mnt/c/code/p"), &probe(&[], true)).unwrap();
    assert!(reason.contains("WSL2 /mnt/ drive"), "{reason}");
    assert_eq!(watch_disabled_reason(Path::new("/home/u/p"), &probe(&[], true)), None);
    assert_eq!(watch_disabled_reason(Path::new("/mnt/c/p"), &probe(&[], false)), None);
    assert_eq!(watch_disabled_reason(Path::new("/mnt/wsl/p"), &probe(&[], true)), None);
}

#[test]
fn force_watch_overrides_the_wsl_rule_and_other_values_do_nothing() {
    assert_eq!(watch_disabled_reason(Path::new("/mnt/c/p"), &probe(&[("CCTING_FORCE_WATCH", "1")], true)), None);
    assert_eq!(watch_disabled_reason(Path::new("/home/p"), &probe(&[("CCTING_NO_WATCH", "true")], false)), None);
}
