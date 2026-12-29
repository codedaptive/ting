// codechi:test zit
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::builder_test_support::idle_shared;
use super::check_freshness_of::check_freshness_of;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::OverCeiling;
use crate::{FreshnessCheck, JobKind};
use ::index::INDEXED_AT_COMMIT_KEY;
use ::repo_state::{fake_vcs::FakeVcs, Layer, Lineage, Revision, VcsError};
use ::store::{location::database_path, Store};
use ::watch_sync::WatchSyncError;

#[test]
fn check_freshness_of_reads_head_only_when_needed() {
    for (case, watched, stale, moved, fresh, revision, calls, expected, reads, last, moved_after) in [
        ("watched unchanged", 1, false, false, false, Some("two"), 1, FreshnessCheck::Current, 0, Some("one"), false),
        ("watched moved", 1, false, true, false, Some("two"), 1, FreshnessCheck::SyncQueued, 1, Some("two"), false),
        ("flat", 0, false, false, false, Some("one"), 2, FreshnessCheck::Current, 2, Some("one"), false),
        ("no live watch", 2, false, false, false, Some("one"), 2, FreshnessCheck::Current, 2, Some("one"), false),
        ("opening", 1, false, true, true, Some("one"), 1, FreshnessCheck::Current, 1, Some("one"), false),
        ("stale watch", 1, true, false, false, Some("one"), 2, FreshnessCheck::Current, 2, Some("one"), false),
        ("failed read", 1, false, true, false, None, 1, FreshnessCheck::SyncQueued, 1, None, true),
    ] {
        let (shared, _) = idle_shared(case);
        let key = HoldKey { root: "/r".into(), folder: Some("alt".into()) };
        let store = Store::open_writer(&database_path(&shared.options.state_dir)).unwrap();
        store.set_metadata(INDEXED_AT_COMMIT_KEY, "one", 1).unwrap();
        let mut hold = Hold::opening(1);
        hold.owner = true;
        hold.store = Some(Arc::new(store));
        hold.watch_stale = stale;
        if watched != 0 {
            let path = if watched == 1 {
                shared.options.state_dir.clone()
            } else {
                shared.options.state_dir.join("missing/x")
            };
            hold.lineage = Some(::watcher::LineageWatch::start(&[path], || {}).unwrap());
        }
        if !fresh {
            hold.head_moved.store(moved, Ordering::SeqCst);
            hold.last_head = Some("one".into());
        }
        shared.lock().holds.insert(key.clone(), hold);
        let count = Rc::new(Cell::new(0));
        let counter = count.clone();
        let vcs = FakeVcs {
            revision: Box::new(move |_| {
                counter.set(counter.get() + 1);
                revision.map(|head| Revision(head.into())).ok_or(VcsError::Unavailable)
            }),
            ..FakeVcs::default()
        };
        for _ in 0..calls {
            assert_eq!(check_freshness_of(&shared, &key, &vcs), Ok(expected), "{case}");
        }
        assert_eq!(count.get(), reads, "{case}");
        let state = shared.lock();
        let hold = state.holds.get(&key).unwrap();
        assert_eq!(hold.head_moved.load(Ordering::SeqCst), moved_after, "{case}");
        assert_eq!(hold.last_head.as_deref(), last, "{case}");
    }
}

#[test]
fn check_freshness_of_coalesces_a_waiting_sync_while_one_runs() {
    let (shared, _) = idle_shared("freshness-running-sync");
    let key = HoldKey { root: "/r".into(), folder: Some("alt".into()) };
    let store = Store::open_writer(&database_path(&shared.options.state_dir)).unwrap();
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "one", 1).unwrap();
    let mut hold = Hold::opening(1);
    hold.owner = true;
    hold.store = Some(Arc::new(store));
    {
        let mut state = shared.lock();
        state.holds.insert(key.clone(), hold);
        state.queue.enqueue(JobKind::Sync, "/r", Some("alt"), &[]).unwrap();
        let running = state.queue.lease_next().unwrap();
        assert_eq!(running.kind, JobKind::Sync, "running");
        assert_eq!(running.root, "/r", "running");
        assert_eq!(running.folder.as_deref(), Some("alt"), "running");
    }
    let vcs = FakeVcs {
        revision: Box::new(|_| Ok(Revision("two".into()))),
        ..FakeVcs::default()
    };
    for case in ["first", "second", "third"] {
        assert_eq!(check_freshness_of(&shared, &key, &vcs), Ok(FreshnessCheck::SyncQueued), "{case}");
        let waiting = shared.lock().queue.state().waiting;
        assert_eq!(waiting.len(), 1, "{case}");
        assert_eq!(waiting[0].kind, JobKind::Sync, "{case}");
        assert_eq!(waiting[0].root, "/r", "{case}");
        assert_eq!(waiting[0].folder.as_deref(), Some("alt"), "{case}");
    }
}

#[test]
fn check_freshness_of_queues_only_a_moved_head_on_a_held_folder() {
    for (case, recorded, now, over, expected, queued) in [
        ("same", Some("one"), "one", false, Ok(FreshnessCheck::Current), false),
        ("empty", Some(""), "", false, Ok(FreshnessCheck::Current), false),
        ("moved", Some("one"), "two", false, Ok(FreshnessCheck::SyncQueued), true),
        ("absent", None, "two", false, Err(WatchSyncError::NotHeld("/r is not held by the index builder".into())), false),
        ("over ceiling", Some("one"), "two", true, Err(WatchSyncError::Failed(OverCeiling { root: "/r".into(), levels: 9 }.message())), false),
    ] {
        let (shared, _) = idle_shared(case);
        let key = HoldKey { root: "/r".into(), folder: Some("alt".into()) };
        if let Some(head) = recorded {
            let store = Store::open_writer(&database_path(&shared.options.state_dir)).unwrap();
            store.set_metadata(INDEXED_AT_COMMIT_KEY, head, 1).unwrap();
            let mut hold = Hold::opening(1);
            hold.owner = true;
            hold.store = Some(Arc::new(store));
            shared.lock().holds.insert(key.clone(), hold);
        }
        let mut vcs = FakeVcs {
            revision: Box::new(move |_| Ok(Revision(now.into()))),
            ..FakeVcs::default()
        };
        if over {
            vcs.lineage = Box::new(|_| {
                Ok(Lineage::Layers(vec![Layer { branch: None, commit: Revision("tip".into()), base: None, changes: vec![] }; 9]))
            });
        }
        assert_eq!(check_freshness_of(&shared, &key, &vcs), expected, "{case}");
        let waiting = shared.lock().queue.state().waiting;
        if queued {
            assert_eq!(waiting.len(), 1, "{case}");
            assert_eq!(waiting[0].kind, JobKind::Sync);
            assert_eq!(waiting[0].root, "/r");
            assert_eq!(waiting[0].folder.as_deref(), Some("alt"));
        } else {
            assert!(waiting.is_empty(), "{case}");
        }
    }
}
