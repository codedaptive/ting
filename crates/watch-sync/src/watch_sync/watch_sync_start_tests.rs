// codechi:test rit
use std::collections::HashMap;

use super::watch_sync_test_support::{fast_options, scripted};
use super::WatchSync;
use ::repo_state::git::temp_dir;
use ::watcher::WatchProbe;
use ::watcher::WatchStartError;

#[test]
fn rit_starts_watching_with_nothing_pending_and_no_sync() {
    let root = temp_dir("watch-sync-start");
    let (runner, calls, _) = scripted(vec![], None);
    let (options, _) = fast_options();
    let sync = WatchSync::start(&root, options, runner).unwrap();
    assert!(sync.is_active() && sync.pending_files().is_empty());
    assert!(calls.try_recv().is_err(), "no sync at start");
    assert!(sync.shared.watcher.lock().unwrap().as_ref().unwrap().scope().is_some());
}

#[test]
fn a_refused_watch_is_a_refused_start() {
    let root = temp_dir("watch-sync-refused");
    let (runner, _, _) = scripted(vec![], None);
    let (mut options, _) = fast_options();
    let env = HashMap::from([("CCTING_NO_WATCH".to_string(), "1".to_string())]);
    options.watch.probe = WatchProbe { env: Some(env), is_wsl: Some(false) };
    assert!(matches!(WatchSync::start(&root, options, runner), Err(WatchStartError::Disabled(_))));
    let (runner, _, _) = scripted(vec![], None);
    let (options, _) = fast_options();
    assert!(matches!(WatchSync::start(&root.join("missing"), options, runner), Err(WatchStartError::Failed(_))));
}
