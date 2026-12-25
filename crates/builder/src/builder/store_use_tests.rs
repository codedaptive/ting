// codechi:test zit
mod integration {
    use std::sync::Arc;

    use super::super::builder_test_support::{default_key, idle_shared, indexed_repo};
    use super::super::hold::Hold;
    use super::super::hold_phase::HoldPhase;
    use super::super::store_use::{StoreUse, UseRecord};
    use ::store::{location::database_path, Store};

    #[test]
    fn zit_a_store_use_is_taken_on_an_open_owned_hold_and_recorded_until_dropped() {
        for (name, closed, owner, removing, taken) in [
            ("open-owned", false, true, false, true),
            ("closed", true, true, false, false),
            ("unowned", false, false, false, false),
            ("removing", false, true, true, false),
        ] {
            let root = indexed_repo(&format!("store-use-{name}"));
            let key = default_key(root.to_string_lossy());
            let (shared, _) = idle_shared(&format!("store-use-{name}"));
            let db = database_path(&root);
            let store = Arc::new(Store::open_writer(&db).unwrap());
            let hold = Hold { phase: HoldPhase::Held, store: Some(store), owner, closed, ..Hold::opening(1) };
            {
                let mut state = shared.lock();
                state.holds.insert(key.clone(), hold);
                if removing { state.removing.insert(key.clone()); }
            }
            let usage = StoreUse::take(&shared, &key, "a reader");
            assert_eq!(usage.is_some(), taken, "{name}");
            if let Some(usage) = &usage {
                assert_eq!(usage.path(), db, "{name}");
            }
            let recorded = shared.lock().store_users.get(&key).cloned();
            assert_eq!(recorded, taken.then(|| vec!["a reader"]), "{name}");
            drop(usage);
            assert!(shared.lock().store_users.is_empty(), "{name}");
        }
    }

    #[test]
    fn zit_a_direct_use_records_its_holder_until_drop_unless_removing() {
        for removing in [false, true] {
            let (shared, _) = idle_shared(&format!("direct-use-{removing}"));
            let key = default_key("/r");
            if removing { shared.lock().removing.insert(key.clone()); }
            let record = UseRecord::begin(&shared, &key, "an init's count read");
            assert_eq!(record.is_some(), !removing, "removing {removing}");
            assert_eq!(shared.lock().store_users.get(&key).cloned(), (!removing).then(|| vec!["an init's count read"]));
            drop(record);
            assert!(shared.lock().store_users.is_empty(), "removing {removing}");
        }
    }
}
