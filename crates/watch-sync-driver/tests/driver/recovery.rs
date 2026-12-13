use super::*;
use std::time::Instant;

#[test]
fn rearms_with_a_full_catch_up_and_keeps_the_banner_until_it_commits() {
    let root = &TempDir::new("rearm-catch-up").path;
    let (runner, calls, fallback) = scripted(vec![], Some(locked()));
    let (synced_tx, synced) = mpsc::channel();
    let (mut options, degrades) = fast_options();
    let synced_tx = std::sync::Mutex::new(synced_tx);
    options.on_synced = Some(std::sync::Arc::new(move |_: &_| {
        let _ = synced_tx.lock().unwrap().send(());
    }));
    let sync = WatchSync::start(root, options, runner).unwrap();
    sync.push_changes(changed(&["a.rs"]));
    degrades.recv_timeout(WAIT).unwrap();
    assert!(degrades.try_recv().is_err());
    assert!(!sync.is_active() && sync.degraded_reason().is_some());
    assert_eq!(calls.try_iter().count(), 6);

    *fallback.lock().unwrap() = None;
    assert!(sync.rearm_after_lock_contention());
    assert!(sync.is_active());
    assert!(!sync.rearm_after_lock_contention(), "already re-armed");
    assert_eq!(calls.recv_timeout(WAIT).unwrap(), rescan(), "the catch-up is a full sync");
    synced.recv_timeout(WAIT).unwrap();
    // `on_synced` runs before `finish`; the banner clears once `finish` has run, which the next push proves by
    // being taken in after it.
    sync.push_changes(changed(&["b.rs"]));
    calls.recv_timeout(WAIT).unwrap();
    assert!(sync.degraded_reason().is_none() && !sync.is_recovering_from_lock());
}

#[test]
fn rearm_clock_controls_the_lock_contention_cooldown() {
    let root = &TempDir::new("rearm-clock").path;
    let (runner, _, _) = scripted(vec![], Some(locked()));
    let (mut options, degrades) = fast_options();
    let clock = Arc::new(Mutex::new(Instant::now()));
    let rearm_clock = clock.clone();
    options.rearm_clock = Arc::new(move || *rearm_clock.lock().unwrap());
    let sync = WatchSync::start(root, options, runner).unwrap();

    sync.push_changes(changed(&["a.rs"]));
    degrades.recv_timeout(WAIT).unwrap();
    assert!(sync.rearm_after_lock_contention());
    degrades.recv_timeout(WAIT).expect("still held: degrades again");
    assert!(!sync.rearm_after_lock_contention(), "unchanged clock is within the cooldown");

    *clock.lock().unwrap() += Duration::from_secs(30);
    assert!(sync.rearm_after_lock_contention(), "the cooldown has elapsed on the injected clock");
}


#[test]
fn brief_contention_is_quiet_and_retries_the_same_paths_until_commit() {
    let root = &TempDir::new("driver-brief").path;
    let (runner, calls, _) = scripted(vec![Some(locked()); 3], None);
    let (mut options, degrades) = fast_options();
    let (send, outcomes) = mpsc::channel();
    let err = send.clone();
    options.on_sync_error = Some(Arc::new(move |e| err.send(Err(e.clone())).unwrap()));
    options.on_synced = Some(Arc::new(move |_| send.send(Ok(())).unwrap()));
    let sync = WatchSync::start(root, options, runner).unwrap();
    sync.push_changes(changed(&["a.rs"]));
    assert_eq!(outcomes.recv_timeout(WAIT).unwrap(), Ok(()));
    assert_eq!(calls.try_iter().collect::<Vec<_>>(), vec![changed(&["a.rs"]); 4]);
    assert!(degrades.try_recv().is_err());
    assert!(sync.is_active() && sync.degraded_reason().is_none());
}

#[test]
fn failed_and_not_held_are_reported_per_attempt_and_cannot_rearm() {
    let root = &TempDir::new("driver-failure").path;
    let first = WatchSyncError::Failed("disk full".into());
    let last = WatchSyncError::NotHeld("index closed".into());
    let (runner, _, _) = scripted(vec![Some(first.clone())], Some(last.clone()));
    let (mut options, degrades) = fast_options();
    let (send, errors) = mpsc::channel();
    options.on_sync_error = Some(Arc::new(move |error| send.send(error.clone()).unwrap()));
    let sync = WatchSync::start(root, options, runner).unwrap();
    sync.push_changes(changed(&["a.rs"]));
    let reason = degrades.recv_timeout(WAIT).unwrap();
    assert!(reason.contains("failed 6 times") && reason.ends_with(last.message()));
    assert_eq!(errors.try_recv().unwrap(), first);
    assert_eq!(errors.try_iter().collect::<Vec<_>>(), vec![last; 5]);
    assert!(!sync.rearm_after_lock_contention());
    assert!(sync.pending_files().is_empty());
}
