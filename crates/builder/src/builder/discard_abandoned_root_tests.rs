// codechi:test rit
//! Tests of `discard_abandoned_root`. They write real lock files and a real SQLite database, so
//! they are integration tests.

mod integration {
    use super::super::builder_test_support::default_key;
    use std::path::Path;

    use super::super::builder_test_support::{idle_shared, OtherProcess};
    use super::super::discard_abandoned_root::discard_abandoned_root;
    use super::super::hold::Hold;
    use super::super::root_key::root_key;
    use super::super::service_shared::ServiceShared;
    use ::host_lock::writer::{writer_pid_path, REBUILD_LOCK_FILE};
    use ::repo_state::git::temp_dir;
    use ::shared::test_pids::dead_pid;
    use ::store::location::database_path;

    /// Makes `root` a checkout whose build was killed before its store schema: a `.git` entry, a 0-byte database file
    /// and a `rebuild.pid` naming a dead process.
    fn killed_build(root: &Path) {
        std::fs::create_dir_all(root.join(".git")).unwrap();
        let db = database_path(root);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        std::fs::write(db, []).unwrap();
        let record = format!("{{\"pid\":{},\"mode\":\"rebuild\",\"startedAt\":1}}\n", dead_pid());
        std::fs::write(writer_pid_path(root, REBUILD_LOCK_FILE), record).unwrap();
    }

    #[test]
    fn zit_discard_abandoned_root_refuses_what_this_builder_holds() {
        // (row, what this builder or another process has on the root (the process kept alive for the call),
        // discarded: the answer, the database gone and the one log line, the key still in `building` after the call:
        // only the caller's own entry, never the call's marker)
        let rows: [(&str, fn(&ServiceShared, &Path) -> Option<OtherProcess>, bool, bool); 4] = [
            ("nothing", |_, _| None, true, false),
            ("held", |shared, root| {
                shared.lock().holds.insert(default_key(root_key(root)), Hold::opening(1));
                None
            }, false, false),
            ("building", |shared, root| {
                shared.lock().building.insert(default_key(root_key(root)));
                None
            }, false, true),
            ("rebuilt by another process", |_, root| {
                let other = OtherProcess::start();
                other.holds(root, REBUILD_LOCK_FILE);
                Some(other)
            }, false, false),
        ];
        let mut failed = Vec::new();
        for (row, (name, setup, expected, building)) in rows.into_iter().enumerate() {
            let root = temp_dir(&format!("discard-abandoned-root-{row}"));
            killed_build(&root);
            let (shared, recorded) = idle_shared(&format!("discard-abandoned-root-{row}"));
            let _other = setup(&shared, &root);
            let guard = discard_abandoned_root(&shared, &root, None);
            let got = guard.is_some();
            drop(guard);
            let gone = !database_path(&root).exists();
            let line = format!("Discarded the unfinished index of {} (its build was killed).", root.display());
            let logged = recorded.logs.all() == vec![line];
            let still_building = shared.lock().building.contains(&default_key(&root_key(&root)));
            let want = (expected, expected, expected, building);
            let have = (got, gone, logged, still_building);
            if have != want {
                failed.push(format!("{name}: expected (answer, gone, logged, building) {want:?}, got {have:?}"));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }

    #[test]
    fn zit_discard_keeps_open_intent_only_for_replacement_build() {
        for (name, blocked, discarded, intent) in [("handoff", false, true, true), ("blocked", true, false, false)] {
            let root = temp_dir(&format!("discard-intent-{name}"));
            killed_build(&root);
            let (shared, _recorded) = idle_shared(&format!("discard-intent-{name}"));
            let key = default_key(root_key(&root));
            shared.lock().open_intents.insert(key.clone());
            let _other = blocked.then(|| {
                let other = OtherProcess::start();
                other.holds(&root, REBUILD_LOCK_FILE);
                other
            });
            let guard = discard_abandoned_root(&shared, &root, None);
            assert_eq!(guard.is_some(), discarded, "{name}");
            let state = guard.unwrap_or_else(|| shared.lock());
            assert_eq!(state.open_intents.contains(&key), intent, "{name}");
            assert!(!state.building.contains(&key), "{name}");
        }
    }

    #[test]
    fn zit_discard_hands_lock_to_seed_queue() {
        let root = temp_dir("discard-seed-handoff");
        killed_build(&root);
        let (shared, _recorded) = idle_shared("discard-seed-handoff");
        let key = root_key(&root);
        let mut guard = discard_abandoned_root(&shared, &root, None).expect("discard succeeds");
        assert!(!guard.building.contains(&default_key(&key)));

        let (attempted, attempt) = std::sync::mpsc::channel();
        let (acquired, acquisition) = std::sync::mpsc::channel();
        let other = shared.clone();
        let other_key = key.clone();
        let waiter = std::thread::spawn(move || {
            attempted.send(other.state.try_lock().is_err()).unwrap();
            let state = other.lock();
            acquired.send(state.building.contains(&default_key(&other_key))).unwrap();
        });
        assert!(attempt.recv().unwrap(), "the returned guard must keep the service locked");
        assert!(matches!(acquisition.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)));
        super::super::queue_seed::queue_seed(&shared, &mut guard, &default_key(&key), &root).unwrap();
        drop(guard);
        assert!(acquisition.recv().unwrap(), "the waiting caller must see the seed queued");
        waiter.join().unwrap();
        assert!(shared.lock().building.contains(&default_key(&key)));
    }
}
