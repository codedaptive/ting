// codechi:test rit
use std::sync::mpsc;

use super::watch_sync_test_support::{changed, locked, rescan, scripted, started, WAIT};
use super::SyncRunner;
use ::repo_state::git::temp_dir;
use ::watcher::ChangeSet;

#[test]
fn push_changes_after_stop_runs_no_sync() {
    let root = temp_dir("push-changes-stopped");
    let (runner, calls, _) = scripted(vec![], None);
    let (mut sync, _) = started(&root, runner);
    sync.stop();

    sync.push_changes(changed(&["src/a.rs"]));
    assert!(calls.recv().is_err(), "the stopped driver has dropped its runner without syncing");
}

// A real driver thread with real debounce and backoff timers: integration (rule 11).
mod integration {
    use super::*;

    #[test]
    fn push_changes_delivers_the_named_paths_to_the_real_driver() {
        let root = temp_dir("push-changes-driver");
        let (runner, calls, _) = scripted(vec![], None);
        let (sync, _) = started(&root, runner);

        sync.push_changes(changed(&["src/a.rs"]));
        assert_eq!(calls.recv_timeout(WAIT).unwrap(), changed(&["src/a.rs"]));
    }

    #[test]
    fn push_changes_keeps_named_paths_pending_until_the_covering_sync_commits() {
        let root = temp_dir("push-changes-pending");
        let (mut runner, calls, _) = scripted(vec![], None);
        let (entered, syncing) = mpsc::channel();
        let (commit, released) = mpsc::channel();
        let mut released = Some(released);
        let gated: SyncRunner = Box::new(move |changes, scope| {
            if let Some(released) = released.take() {
                entered.send(()).unwrap();
                released.recv_timeout(WAIT).unwrap();
            }
            runner(changes, scope)
        });
        let (sync, _) = started(&root, gated);

        sync.push_changes(ChangeSet {
            added: vec!["added.rs".into()],
            changed: vec!["changed.rs".into()],
            removed: vec!["removed.rs".into()],
            ..ChangeSet::default()
        });
        syncing.recv_timeout(WAIT).unwrap();
        assert_eq!(sync.pending_files().iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), ["added.rs", "changed.rs", "removed.rs"]);
        commit.send(()).unwrap();
        assert_eq!(calls.recv_timeout(WAIT).unwrap(), changed(&["added.rs", "changed.rs", "removed.rs"]));

        // The next runner call starts only after finish has cleared the first sync's covered paths.
        sync.push_changes(changed(&["next.rs"]));
        assert_eq!(calls.recv_timeout(WAIT).unwrap(), changed(&["next.rs"]));
        assert!(sync.pending_files().iter().all(|p| p.path == "next.rs"), "{:?}", sync.pending_files());
    }

    #[test]
    fn push_changes_uses_a_full_rescan_only_above_five_hundred_paths() {
        for count in [501, 500] {
            let root = temp_dir(&format!("push-changes-ceiling-{count}"));
            let (runner, calls, _) = scripted(vec![], None);
            let (sync, _) = started(&root, runner);
            let changes = ChangeSet { changed: (0..count).map(|n| format!("src/{n:03}.rs")).collect(), ..ChangeSet::default() };
            sync.push_changes(changes.clone());
            assert_eq!(calls.recv_timeout(WAIT).unwrap(), if count > 500 { rescan() } else { changes });
        }
    }

    #[test]
    fn push_changes_retries_contention_until_the_watcher_parks() {
        let root = temp_dir("push-changes-contention");
        let (runner, calls, _) = scripted(vec![], Some(locked()));
        let (sync, degrades) = started(&root, runner);

        sync.push_changes(changed(&["src/a.rs"]));
        degrades.recv_timeout(WAIT).unwrap();
        assert_eq!(calls.try_iter().count(), 6);
        assert!(!sync.is_active());
        assert!(sync.degraded_reason().is_some());
    }
}
