// codechi:test rit
use super::watch_sync_test_support::{changed, locked, push, scripted, started, WAIT};
use ::repo_state::git::temp_dir;

// A real driver thread with real debounce and backoff timers: integration (rule 11).
mod integration {
    use super::*;

    #[test]
    fn a_change_set_runs_one_sync_of_its_paths() {
        let root = temp_dir("driver-runs");
        let (runner, calls, _) = scripted(vec![], None);
        let (sync, _) = started(&root, runner);
        push(&sync, changed(&["a.rs"]));
        assert_eq!(calls.recv_timeout(WAIT).unwrap(), changed(&["a.rs"]));
    }

    #[test]
    fn contention_is_retried_and_then_degrades_once_closing_the_watcher() {
        let root = temp_dir("driver-degrades");
        let (runner, calls, _) = scripted(vec![], Some(locked()));
        let (sync, degrades) = started(&root, runner);
        push(&sync, changed(&["a.rs"]));
        let reason = degrades.recv_timeout(WAIT).expect("a degrade after the retry budget");
        assert!(reason.contains("auto-sync disabled"));
        assert_eq!(calls.try_iter().count(), 6, "the first try and five retries");
        assert!(!sync.is_active());
        assert!(sync.shared.watcher.lock().unwrap().is_none(), "the watcher is closed");
        assert!(degrades.try_recv().is_err(), "once");
    }

    #[test]
    fn brief_contention_recovers_without_a_degrade() {
        let root = temp_dir("driver-brief");
        let (runner, calls, _) = scripted(vec![Some(locked()), Some(locked()), Some(locked())], None);
        let (sync, degrades) = started(&root, runner);
        push(&sync, changed(&["a.rs"]));
        for _ in 0..4 {
            assert_eq!(calls.recv_timeout(WAIT).unwrap(), changed(&["a.rs"]), "the same paths each try");
        }
        assert!(degrades.try_recv().is_err());
        assert!(sync.is_active() && sync.degraded_reason().is_none());
    }
}
