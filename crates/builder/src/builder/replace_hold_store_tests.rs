// codechi:test rit
use std::sync::Arc;

use super::builder_test_support::{default_key, idle_shared, indexed_repo};
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::replace_hold_store::replace_hold_store;
use ::store::location::database_path;
use ::store::Store;

#[test]
fn rit_replace_hold_store_tracks_the_live_handle_without_owning_it() {
    let root = indexed_repo("replace-hold-store-repo");
    let (shared, _) = idle_shared("replace-hold-store");
    let key = default_key(root.to_string_lossy());
    let db = database_path(&root);
    let old = Arc::new(Store::open_writer(&db).unwrap());
    for (case, generation, live, release) in [
        ("live hold", 1, true, false),
        ("wrong generation", 2, false, false),
        ("released after swap", 1, true, true),
    ] {
        let fresh = Arc::new(Store::open_writer(&db).unwrap());
        let mut hold = Hold::opening(1);
        hold.phase = HoldPhase::Held;
        hold.owner = true;
        hold.store = Some(old.clone());
        let records = hold.records.clone();
        *records.write().unwrap() = Arc::downgrade(&old);
        let mut state = shared.lock();
        state.holds.insert(key.clone(), hold);
        let displaced = replace_hold_store(&mut state, &key, generation, &fresh);
        let hold = state.holds.get_mut(&key).unwrap();
        let expected = if live { &fresh } else { &old };
        assert!(Arc::ptr_eq(hold.store.as_ref().unwrap(), expected), "{case}");
        assert!(Arc::ptr_eq(&records.read().unwrap().upgrade().unwrap(), expected), "{case}");
        if live {
            assert!(Arc::ptr_eq(&displaced.unwrap(), &old), "{case}");
        } else {
            assert!(displaced.is_none(), "{case}");
        }
        if release {
            drop(fresh);
            drop(hold.store.take());
            assert!(records.read().unwrap().upgrade().is_none(), "{case}");
        }
    }
}
