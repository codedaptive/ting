// codechi:test rit
use std::collections::HashMap;
use std::sync::atomic::Ordering;

use super::{FileWatcher, WatchOptions};
use ::repo_state::git::temp_dir;
use crate::WatchProbe;

#[test]
fn dropping_the_handle_ends_the_watcher_thread() {
    let root = temp_dir("drop");
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let watcher = FileWatcher::start(&root, WatchOptions { probe, ..WatchOptions::default() }, |_| {}).unwrap();
    let shared = watcher.shared.clone();
    drop(watcher);
    assert!(!shared.running.load(Ordering::SeqCst));
}
