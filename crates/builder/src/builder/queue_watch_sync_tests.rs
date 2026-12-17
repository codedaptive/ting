// codechi:test rit
use std::sync::Arc;

use super::builder_test_support;
use super::builder_test_support::idle_shared;
use super::hold::Hold;
use super::queue_watch_sync::queue_watch_sync;
use ::watcher::ChangeSet;
use crate::JobKind;
use ::watch_sync::WatchSyncError;
use super::builder_test_support::default_key;

fn changes() -> ChangeSet {
    ChangeSet { changed: vec!["src/b.rs".into(), "src/a.rs".into()], removed: vec!["src/a.rs".into()], ..ChangeSet::default() }
}

#[test]
fn a_hold_that_takes_no_writes_queues_nothing() {
    let (shared, _) = idle_shared("queue-watch-sync-unheld");
    let weak = Arc::downgrade(&shared);
    let released = Err(WatchSyncError::Failed("/r was released by the index builder".into()));
    assert_eq!(queue_watch_sync(&weak, &default_key("/r"), 1, &changes()), released, "no hold");
    shared.lock().holds.insert(default_key("/r"), Hold::opening(1));
    assert_eq!(queue_watch_sync(&weak, &default_key("/r"), 1, &changes()), released, "not this process's to write");
    assert!(shared.lock().queue.state().waiting.is_empty());
    drop(shared);
    assert_eq!(queue_watch_sync(&weak, &default_key("/r"), 1, &changes()), released, "the service is gone");
}

mod integration {
    use super::*;

    #[test]
    fn a_change_set_is_queued_as_one_watch_sync_of_its_paths_and_a_release_ends_the_wait() {
        let (shared, _) = idle_shared("queue-watch-sync");
        let mut hold = Hold::opening(1);
        hold.owner = true;
        shared.lock().holds.insert(default_key("/r"), hold);
        let weak = Arc::downgrade(&shared);
        let waiter = std::thread::spawn(move || queue_watch_sync(&weak, &default_key("/r"), 1, &changes()));
        let mut state = shared.lock();
        while state.waiters.is_empty() {
            state = shared.wait(state, super::builder_test_support::LIMIT);
        }
        let waiting = state.queue.state().waiting;
        assert_eq!(waiting.len(), 1);
        assert_eq!((waiting[0].kind, waiting[0].paths.clone()), (JobKind::WatchSync, vec!["src/a.rs".to_string(), "src/b.rs".to_string()]));
        state.holds.get_mut(&default_key("/r")).unwrap().closed = true;
        drop(state);
        shared.notify();
        assert_eq!(
            waiter.join().unwrap(),
            Err(WatchSyncError::Failed("/r was released by the index builder".into()))
        );
    }

    #[test]
    fn a_rescan_is_queued_with_no_paths() {
        let (shared, _) = idle_shared("queue-watch-sync-rescan");
        let mut hold = Hold::opening(1);
        hold.owner = true;
        shared.lock().holds.insert(default_key("/r"), hold);
        let weak = Arc::downgrade(&shared);
        let rescan = ChangeSet { full_rescan: true, changed: vec!["x".into()], ..ChangeSet::default() };
        let waiter = std::thread::spawn(move || queue_watch_sync(&weak, &default_key("/r"), 1, &rescan));
        let mut state = shared.lock();
        while state.waiters.is_empty() {
            state = shared.wait(state, super::builder_test_support::LIMIT);
        }
        assert!(state.queue.state().waiting[0].paths.is_empty());
        state.stopping = true;
        drop(state);
        shared.notify();
        assert!(waiter.join().unwrap().is_err());
    }
}
