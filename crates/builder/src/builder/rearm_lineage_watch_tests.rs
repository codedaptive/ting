// codechi:test zit
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::builder_test_support::idle_shared;
use super::check_freshness_of::check_freshness_of;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::lineage_event::LineageEvent;
use super::rearm_lineage_watch::rearm_lineage_watch;
use crate::FreshnessCheck;
use ::index::INDEXED_AT_COMMIT_KEY;
use ::repo_state::{fake_vcs::FakeVcs, Revision};
use ::store::{location::database_path, Store};
use ::watcher::LineageWatch;

mod integration {
    use super::*;

    #[test]
    fn rearm_lineage_watch_switches_or_keeps_the_live_watch() {
        for (case, old_live, event_kind, arm, expected_arm, moved, watching, reads) in [
            ("moved", false, 0, 0, 1, true, true, 1),
            ("unreadable", true, 1, 0, 0, true, true, 1),
            ("stale arm", true, 0, 5, 0, false, true, 0),
            ("same", true, 2, 0, 0, false, true, 0),
        ] {
            let (shared, _) = idle_shared(case);
            let key = HoldKey { root: "/r".into(), folder: Some("alt".into()) };
            let dir_b = shared.options.state_dir.join("other");
            std::fs::create_dir(&dir_b).unwrap();
            let store = Store::open_writer(&database_path(&shared.options.state_dir)).unwrap();
            store.set_metadata(INDEXED_AT_COMMIT_KEY, "one", 1).unwrap();
            let mut hold = Hold::opening(1);
            hold.owner = true;
            hold.store = Some(Arc::new(store));
            let old = if old_live { shared.options.state_dir.clone() } else { shared.options.state_dir.join("missing/x") };
            hold.lineage = Some(LineageWatch::start(&[old], || {}).unwrap());
            hold.lineage_arm = 0;
            hold.head_moved.store(false, Ordering::SeqCst);
            hold.last_head = Some("one".into());
            shared.lock().holds.insert(key.clone(), hold);
            let count = Rc::new(Cell::new(0));
            let counter = count.clone();
            let vcs = FakeVcs {
                revision: Box::new(move |_| {
                    counter.set(counter.get() + 1);
                    Ok(Revision("one".into()))
                }),
                ..FakeVcs::default()
            };
            let event = match event_kind {
                0 => LineageEvent::Moved(vec![dir_b]),
                1 => LineageEvent::Unreadable,
                _ => LineageEvent::Same,
            };
            rearm_lineage_watch(&shared, &key, 1, arm, event);
            {
                let state = shared.lock();
                let hold = state.holds.get(&key).unwrap();
                assert_eq!(hold.lineage_arm, expected_arm, "{case}");
                assert_eq!(hold.head_moved.load(Ordering::SeqCst), moved, "{case}");
                assert_eq!(hold.lineage.is_some(), watching, "{case}");
                if let Some(lineage) = &hold.lineage {
                    assert!(lineage.is_watching(), "{case}");
                }
            }
            for _ in 0..2 {
                assert_eq!(check_freshness_of(&shared, &key, &vcs), Ok(FreshnessCheck::Current), "{case}");
            }
            assert_eq!(count.get(), reads, "{case}");
            if case == "unreadable" {
                rearm_lineage_watch(&shared, &key, 1, arm, LineageEvent::Moved(vec![shared.options.state_dir.clone()]));
                let state = shared.lock();
                let hold = state.holds.get(&key).unwrap();
                assert_eq!(hold.lineage_arm, 1);
                assert!(hold.head_moved.load(Ordering::SeqCst));
                assert!(hold.lineage.as_ref().unwrap().is_watching());
            }
        }
    }
}
