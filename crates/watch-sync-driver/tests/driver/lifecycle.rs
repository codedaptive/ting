use super::*;
use watcher_events::WatchStartError;

#[test]
fn starts_watching_with_nothing_pending_and_no_sync() {
    let root = &TempDir::new("watch-sync-start").path;
    let (runner, calls, _) = scripted(vec![], None);
    let (options, _) = fast_options();
    let sync = WatchSync::start(root, options, runner).unwrap();
    assert!(sync.is_active() && sync.pending_files().is_empty());
    assert!(calls.try_recv().is_err(), "no sync at start");
    drop(sync);
    assert_eq!(calls.recv_timeout(WAIT), Err(mpsc::RecvTimeoutError::Disconnected));
}

#[test]
fn a_refused_watch_is_a_refused_start() {
    let root = &TempDir::new("watch-sync-refused").path;
    let (runner, _, _) = scripted(vec![], None);
    let (mut options, _) = fast_options();
    let env = HashMap::from([("CCTING_NO_WATCH".to_string(), "1".to_string())]);
    options.watch.probe = WatchProbe { env: Some(env), is_wsl: Some(false) };
    assert!(matches!(WatchSync::start(root, options, runner), Err(WatchStartError::Disabled(_))));
    let (runner, _, _) = scripted(vec![], None);
    let (options, _) = fast_options();
    assert!(matches!(WatchSync::start(&root.join("missing"), options, runner), Err(WatchStartError::Failed(_))));
}

#[test]
fn stopping_twice_ends_the_driver_and_disables_rearm_even_after_contention() {
    let root = &TempDir::new("stop-sync").path;
    let (runner, calls, _) = scripted(vec![], Some(locked()));
    let (mut sync, degrades) = started(root, runner);
    sync.push_changes(changed(&["a.rs"]));
    let reason = degrades.recv_timeout(WAIT).unwrap();
    assert_eq!(calls.try_iter().count(), 6);
    sync.stop();
    sync.stop();
    sync.push_changes(changed(&["ignored.rs"]));
    assert!(calls.recv_timeout(WAIT).is_err());
    assert!(!sync.is_active() && !sync.rearm_after_lock_contention());
    assert_eq!(sync.degraded_reason(), Some(reason));
}
