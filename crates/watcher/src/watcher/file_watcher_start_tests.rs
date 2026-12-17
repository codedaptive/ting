// codechi:test rit
use std::collections::HashMap;

use super::{FileWatcher, WatchOptions, WatchStartError};
use ::repo_state::git::temp_dir;
use crate::WatchProbe;

fn no_watch() -> WatchOptions {
    let env = HashMap::from([("CCTING_NO_WATCH".to_string(), "1".to_string())]);
    WatchOptions { probe: WatchProbe { env: Some(env), is_wsl: Some(false) }, ..WatchOptions::default() }
}

#[test]
fn the_watch_policy_can_refuse_a_start() {
    let root = temp_dir("start-disabled");
    let started = FileWatcher::start(&root, no_watch(), |_| {});
    assert_eq!(started.err(), Some(WatchStartError::Disabled("CCTING_NO_WATCH=1 is set".into())));
}

#[test]
fn a_missing_root_is_a_failed_start() {
    let base = temp_dir("start-missing");
    let root = base.join("gone");
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let started = FileWatcher::start(&root, WatchOptions { probe, ..WatchOptions::default() }, |_| {});
    assert!(matches!(started, Err(WatchStartError::Failed(_))));
}

#[test]
fn rit_a_real_root_starts_active() {
    let root = temp_dir("start-real");
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let watcher = FileWatcher::start(&root, WatchOptions { probe, ..WatchOptions::default() }, |_| {}).unwrap();
    assert!(watcher.is_active());
    assert_eq!(watcher.degraded_reason(), None);
}
