// codechi:test rit
use std::collections::HashMap;

use super::{FileWatcher, WatchOptions};
use ::repo_state::git::temp_dir;
use crate::WatchProbe;

#[test]
fn stopping_ends_the_watch_and_is_idempotent() {
    let root = temp_dir("stop");
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let mut watcher = FileWatcher::start(&root, WatchOptions { probe, ..WatchOptions::default() }, |_| {}).unwrap();
    watcher.stop();
    assert!(!watcher.is_active());
    watcher.stop();
    assert!(!watcher.is_active());
    assert_eq!(watcher.degraded_reason(), None, "a stopped watcher is not a degraded one");
}
