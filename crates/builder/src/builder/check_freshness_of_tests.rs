// codechi:test zit
use std::sync::Arc;

use super::builder_test_support::idle_shared;
use super::check_freshness_of::check_freshness_of;
use super::hold::Hold;
use super::hold_key::HoldKey;
use crate::{FreshnessCheck, JobKind};
use ::index::INDEXED_AT_COMMIT_KEY;
use ::repo_state::{fake_vcs::FakeVcs, Revision};
use ::store::{location::database_path, Store};
use ::watch_sync::WatchSyncError;

#[test]
fn check_freshness_of_queues_only_a_moved_head_on_a_held_folder() {
    for (case, recorded, now, expected, queued) in [
        ("same", Some("one"), "one", Ok(FreshnessCheck::Current), false),
        ("empty", Some(""), "", Ok(FreshnessCheck::Current), false),
        ("moved", Some("one"), "two", Ok(FreshnessCheck::SyncQueued), true),
        ("absent", None, "two", Err(WatchSyncError::NotHeld("/r is not held by the index builder".into())), false),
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
        let vcs = FakeVcs {
            revision: Box::new(move |_| Ok(Revision(now.into()))),
            ..FakeVcs::default()
        };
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
