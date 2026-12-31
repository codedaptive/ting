// codechi:test rit
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::watch_sync_state_rearm::LOCK_REARM_COOLDOWN;

use super::watch_sync_test_support::{changed, fast_options, locked, push, rescan, scripted, started, WAIT};
use super::{WatchSync, WatchSyncError};
use ::repo_state::git::temp_dir;

// A real driver thread with real debounce and backoff timers: integration (rule 11).
mod integration {
    use super::*;

    #[test]
    fn rit_rearms_with_a_full_catch_up_and_keeps_the_banner_until_it_commits() {
        let root = temp_dir("rearm-catch-up");
        let (runner, calls, fallback) = scripted(vec![], Some(locked()));
        let (synced_tx, synced) = mpsc::channel();
        let (mut options, degrades) = fast_options();
        let synced_tx = std::sync::Mutex::new(synced_tx);
        options.on_synced = Some(std::sync::Arc::new(move |_: &_| {
            let _ = synced_tx.lock().unwrap().send(());
        }));
        let sync = WatchSync::start(&root, options, runner).unwrap();
        push(&sync, changed(&["a.rs"]));
        degrades.recv_timeout(WAIT).unwrap();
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
        push(&sync, changed(&["b.rs"]));
        calls.recv_timeout(WAIT).unwrap();
        assert!(sync.degraded_reason().is_none() && !sync.is_recovering_from_lock());
    }

    #[test]
    fn rit_a_failed_rearm_is_throttled() {
        let root = temp_dir("rearm-throttled");
        let (runner, _, _) = scripted(vec![], Some(locked()));
        let (sync, degrades) = started(&root, runner);
        push(&sync, changed(&["a.rs"]));
        degrades.recv_timeout(WAIT).unwrap();
        assert!(sync.rearm_after_lock_contention());
        degrades.recv_timeout(WAIT).expect("still held: degrades again");
        assert!(!sync.rearm_after_lock_contention(), "within the cooldown");
    }

    #[test]
    fn rit_rearm_clock_controls_the_lock_contention_cooldown() {
        let root = temp_dir("rearm-clock");
        let (runner, _, _) = scripted(vec![], Some(locked()));
        let (mut options, degrades) = fast_options();
        let clock = Arc::new(Mutex::new(Instant::now()));
        let rearm_clock = clock.clone();
        options.rearm_clock = Arc::new(move || *rearm_clock.lock().unwrap());
        let sync = WatchSync::start(&root, options, runner).unwrap();

        push(&sync, changed(&["a.rs"]));
        degrades.recv_timeout(WAIT).unwrap();
        assert!(sync.rearm_after_lock_contention());
        degrades.recv_timeout(WAIT).expect("still held: degrades again");
        assert!(!sync.rearm_after_lock_contention(), "unchanged clock is within the cooldown");

        *clock.lock().unwrap() += LOCK_REARM_COOLDOWN;
        assert!(sync.rearm_after_lock_contention(), "the cooldown has elapsed on the injected clock");
    }

    #[test]
    fn repeated_failures_are_not_rearmed() {
        let root = temp_dir("rearm-failures");
        let (runner, _, _) = scripted(vec![], Some(WatchSyncError::Failed("boom".into())));
        let (sync, degrades) = started(&root, runner);
        push(&sync, changed(&["a.rs"]));
        assert!(degrades.recv_timeout(WAIT).unwrap().contains("Last error: boom"));
        assert!(!sync.rearm_after_lock_contention());
    }
}
