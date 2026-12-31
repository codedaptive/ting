// codechi:test zit
mod integration {
    use super::super::builder_test_support::{default_key, indexed_repo, service};
    use super::super::caught_up::caught_up;
    use super::super::hold_result::HoldResult;
    use super::super::hold_root::hold_root;
    use super::super::remove_index_root::remove_index_root;
    use super::super::store_use::{StoreUse, UseRecord};
    use ::store::location::database_path;
    use ::watch_sync::WatchSyncError;
    use rusqlite::{types::Value, Connection, OpenFlags};
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    #[derive(Debug, PartialEq)]
    enum Entry {
        Folder,
        Bytes(Vec<u8>),
        Tables(BTreeMap<String, Vec<String>>),
    }

    fn committed_tables(db: &Path) -> BTreeMap<String, Vec<String>> {
        let connection = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        let mut listing = connection.prepare("SELECT name FROM sqlite_master WHERE type = 'table'").unwrap();
        let names: Vec<String> =
            listing.query_map([], |row| row.get(0)).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        let mut tables = BTreeMap::new();
        for name in names {
            let mut statement = connection.prepare(&format!("SELECT * FROM \"{name}\"")).unwrap();
            let columns = statement.column_count();
            let mut rows: Vec<String> = statement.query_map([], |row| {
                let values = (0..columns).map(|column| row.get::<_, Value>(column)).collect::<Result<Vec<_>, _>>()?;
                Ok(format!("{values:?}"))
            }).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
            rows.sort();
            tables.insert(name, rows);
        }
        tables
    }

    fn snapshot(folder: &Path) -> BTreeMap<PathBuf, Entry> {
        fn collect(folder: &Path, prefix: &Path, entries: &mut BTreeMap<PathBuf, Entry>) {
            for entry in std::fs::read_dir(folder).unwrap() {
                let entry = entry.unwrap();
                let name = entry.file_name();
                let relative = prefix.join(&name);
                if entry.file_type().unwrap().is_dir() {
                    entries.insert(relative.clone(), Entry::Folder);
                    collect(&entry.path(), &relative, entries);
                    continue;
                }
                let name = name.to_string_lossy();
                if ["-wal", "-shm"].iter().any(|side| name.ends_with(side)) {
                    continue;
                }
                let bytes = std::fs::read(entry.path()).unwrap();
                let content = if bytes.starts_with(b"SQLite format 3\0") {
                    Entry::Tables(committed_tables(&entry.path()))
                } else {
                    Entry::Bytes(bytes)
                };
                entries.insert(relative, content);
            }
        }
        let mut entries = BTreeMap::new();
        collect(folder, Path::new(""), &mut entries);
        entries
    }

    #[test]
    fn zit_uninit_with_another_handle_open_removes_nothing() {
        let root = indexed_repo("uninit-other-handle");
        let (service, _) = service("uninit-other-handle");
        let key = root.to_string_lossy().into_owned();
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        caught_up(&service.shared, &key, None);
        let held = StoreUse::take(&service.shared, &default_key(&key), "a sibling's seed read").unwrap();
        let db = database_path(&root);
        let folder = db.parent().unwrap();
        assert!(folder.join("writer.pid").exists());
        let before = snapshot(folder);
        match remove_index_root(&service.shared, &key, None) {
            Err(WatchSyncError::LockUnavailable(message)) => {
                assert!(message.contains(&format!("PID {}", std::process::id())));
                assert!(message.contains("a sibling's seed read"));
            }
            other => panic!("unexpected result: {other:?}"),
        }
        assert_eq!(snapshot(folder), before);
        drop(held);
    }

    #[test]
    fn zit_uninit_with_a_direct_open_removes_nothing() {
        let root = indexed_repo("uninit-direct-open");
        let name = root.to_string_lossy().into_owned();
        let key = default_key(&name);
        let (shared, _) = super::super::builder_test_support::idle_shared("uninit-direct-open");
        let record = UseRecord::begin(&shared, &key, "an init's count read").unwrap();
        let db = database_path(&root);
        let reader = ::store::Store::open_reader(&db).unwrap();
        let folder = db.parent().unwrap();
        let journal = folder.join("ccting.db-journal");
        let journal_bytes = b"\0journal left beside the store".to_vec();
        std::fs::write(&journal, &journal_bytes).unwrap();
        let before = snapshot(folder);
        match remove_index_root(&shared, &name, None) {
            Err(WatchSyncError::LockUnavailable(message)) => assert!(message.contains("an init's count read")),
            other => panic!("unexpected result: {other:?}"),
        }
        assert_eq!(snapshot(folder), before);
        assert_eq!(std::fs::read(&journal).unwrap(), journal_bytes);
        drop(reader);
        drop(record);
    }

    #[cfg(unix)]
    #[test]
    fn zit_uninit_unlinks_a_linked_index_folder_without_entering_it() {
        use std::fs;
        use std::os::unix::fs::symlink;
        let root = super::super::builder_test_support::repo("uninit-linked-folder");
        let outside = ::repo_state::git::temp_dir("uninit-linked-outside");
        fs::write(outside.join("ccting.db"), "outside database").unwrap();
        fs::write(outside.join("notes.txt"), "outside notes").unwrap();
        let writer = outside.join("writer.pid");
        let lock = ::host_lock::writer::WriterLockInfo::stamped(&root, "builder", 1);
        let writer_bytes = serde_json::to_vec(&lock).unwrap();
        fs::write(&writer, &writer_bytes).unwrap();
        let before = snapshot(&outside);
        let link = root.join(".ccting");
        symlink(&*outside, &link).unwrap();
        let (shared, _) = super::super::builder_test_support::idle_shared("uninit-linked-folder");
        assert_eq!(remove_index_root(&shared, &root.to_string_lossy(), None), Ok(crate::IndexRemoval {
            removed: true,
            kept: vec![],
            unlinked: vec![link.to_string_lossy().into_owned()],
        }));
        assert!(fs::symlink_metadata(&link).is_err());
        assert_eq!(fs::read(writer).unwrap(), writer_bytes);
        assert_eq!(snapshot(&outside), before);
    }

    #[test]
    fn zit_uninit_waits_for_a_closing_release_then_removes() {
        let root = indexed_repo("uninit-closing-release");
        let (service, _) = service("uninit-closing-release");
        let name = root.to_string_lossy().into_owned();
        let key = default_key(&name);
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        caught_up(&service.shared, &name, None);
        service.shared.lock().holds.get_mut(&key).unwrap().closed = true;
        let shared = service.shared.clone();
        let worker = std::thread::spawn(move || remove_index_root(&shared, &name, None));
        let mut state = service.shared.lock();
        while !state.building.contains(&key) {
            state = service.shared.wait_for_change(state);
        }
        assert!(database_path(&root).exists());
        let hold = state.holds.get_mut(&key).unwrap();
        let handles = (hold.watch.take(), hold.lineage.take(), hold.search.take(), hold.store.take());
        drop(state);
        drop(handles);
        service.shared.lock().holds.remove(&key).unwrap();
        service.shared.notify();
        assert_eq!(worker.join().unwrap(), Ok(crate::IndexRemoval { removed: true, kept: vec![], unlinked: vec![] }));
        assert!(!database_path(&root).parent().unwrap().exists());
    }

    #[test]
    fn zit_uninit_after_another_release_with_a_live_use_removes_nothing() {
        let root = indexed_repo("uninit-closing-release-live-use");
        let (service, _) = service("uninit-closing-release-live-use");
        let name = root.to_string_lossy().into_owned();
        let key = default_key(&name);
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        caught_up(&service.shared, &name, None);
        let held = StoreUse::take(&service.shared, &key, "a sibling's seed read").unwrap();
        let db = database_path(&root);
        let folder = db.parent().unwrap();
        let before = snapshot(folder);
        service.shared.lock().holds.get_mut(&key).unwrap().closed = true;
        let shared = service.shared.clone();
        let worker = std::thread::spawn(move || remove_index_root(&shared, &name, None));
        let mut state = service.shared.lock();
        while !state.building.contains(&key) {
            state = service.shared.wait_for_change(state);
        }
        let hold = state.holds.remove(&key).unwrap();
        drop(state);
        drop(hold);
        service.shared.notify();
        match worker.join().unwrap() {
            Err(WatchSyncError::LockUnavailable(message)) => assert!(message.contains("a sibling's seed read")),
            other => panic!("unexpected result: {other:?}"),
        }
        assert_eq!(snapshot(folder), before);
        drop(held);
    }

    #[test]
    fn zit_uninit_removes_a_stale_rebuild_lock() {
        let root = indexed_repo("uninit-stale-rebuild-lock");
        let db = database_path(&root);
        let folder = db.parent().unwrap();
        std::fs::write(
            folder.join("rebuild.pid"),
            format!("{{\"pid\":{},\"mode\":\"rebuild\",\"startedAt\":1}}\n", ::shared::test_pids::dead_pid()),
        ).unwrap();
        let (shared, _) = super::super::builder_test_support::idle_shared("uninit-stale-rebuild-lock");
        assert_eq!(
            remove_index_root(&shared, &root.to_string_lossy(), None),
            Ok(crate::IndexRemoval { removed: true, kept: vec![], unlinked: vec![] }),
        );
        assert!(!folder.exists());
    }

    #[cfg(unix)]
    #[test]
    fn zit_uninit_never_removes_an_unclassifiable_store() {
        use std::fs;
        use std::os::unix::fs::PermissionsExt;

        struct RestorePermissions(PathBuf, fs::Permissions);
        impl Drop for RestorePermissions {
            fn drop(&mut self) {
                let _ = fs::set_permissions(&self.0, self.1.clone());
            }
        }

        for scratch in [false, true] {
            let root = indexed_repo(&format!("uninit-unclassifiable-{scratch}"));
            let db = database_path(&root);
            let folder = db.parent().unwrap();
            let blocked = if scratch {
                fs::create_dir(folder.join("rebuild")).unwrap();
                let path = folder.join("rebuild/ccting.db");
                fs::write(&path, vec![b'x'; 100]).unwrap();
                path
            } else {
                db.clone()
            };
            let before = fs::read(&blocked).unwrap();
            let restore = RestorePermissions(blocked.clone(), fs::metadata(&blocked).unwrap().permissions());
            fs::set_permissions(&blocked, fs::Permissions::from_mode(0o000)).unwrap();
            if fs::File::open(&blocked).is_ok() {
                eprintln!("skipped: ccting.db stays readable");
                drop(restore);
                return;
            }
            let (shared, _) = super::super::builder_test_support::idle_shared(&format!("uninit-unclassifiable-{scratch}"));
            let result = remove_index_root(&shared, &root.to_string_lossy(), None);
            drop(restore);
            let result = result.unwrap();
            assert_eq!(result.removed, scratch, "scratch {scratch}: {result:?}");
            assert!(result.kept.contains(&crate::KeptIndexEntry {
                path: blocked.to_string_lossy().into_owned(),
                reason: crate::KeptIndexReason::Foreign,
            }), "scratch {scratch}: {result:?}");
            assert_eq!(fs::read(&blocked).unwrap(), before, "scratch {scratch}");
            if scratch { assert!(!db.exists()); }
        }
    }

    #[cfg(windows)]
    #[test]
    fn zit_uninit_windows_open_file_stops_in_order() {
        use std::fs::{self, OpenOptions};
        use std::os::windows::fs::OpenOptionsExt;
        use super::super::builder_test_support::idle_shared;
        let root = super::super::builder_test_support::indexed_repo("uninit-open-file");
        let db = database_path(&root);
        let folder = db.parent().unwrap();
        for name in ["ccting-search.db", "db.key"] {
            fs::write(folder.join(name), "data").unwrap();
        }
        let file = OpenOptions::new().read(true).share_mode(1 | 2).open(&db).unwrap();
        let (shared, _) = idle_shared("uninit-open-file");
        let result = remove_index_root(&shared, &root.to_string_lossy(), None);
        match result {
            Err(WatchSyncError::Failed(message)) => {
                assert!(message.contains(&db.to_string_lossy().to_string()));
                let left = message.split_once("left:").unwrap().1;
                assert!(left.contains(&db.to_string_lossy().to_string()));
                assert!(left.contains(&folder.join("db.key").to_string_lossy().to_string()));
            }
            other => panic!("unexpected result: {other:?}"),
        }
        assert!(db.exists());
        assert!(folder.join("db.key").exists());
        assert!(!folder.join("ccting.db-wal").exists());
        assert!(!folder.join("ccting-search.db").exists());
        drop(file);
    }

    #[test]
    fn zit_uninit_at_shutdown_removes_nothing() {
        let root = indexed_repo("uninit-stopping");
        let (service, _) = service("uninit-stopping");
        let key = root.to_string_lossy().into_owned();
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        caught_up(&service.shared, &key, None);
        {
            let mut state = service.shared.lock();
            state.holds.get_mut(&default_key(&key)).unwrap().closed = true;
            state.stopping = true;
        }
        let db = database_path(&root);
        let folder = db.parent().unwrap();
        let before = snapshot(folder);
        assert!(folder.join("writer.pid").exists());
        assert_eq!(
            remove_index_root(&service.shared, &key, None),
            Err(WatchSyncError::Failed("the index builder is stopping, nothing was removed, run uninit again".into()))
        );
        assert_eq!(snapshot(folder), before);
        let state = service.shared.lock();
        let queue = state.queue.state();
        assert!(queue.waiting.is_empty() && queue.running.is_empty(), "uninit queued nothing while the builder stops");
        assert!(state.removing.is_empty() && !state.building.contains(&default_key(&key)));
    }
}
