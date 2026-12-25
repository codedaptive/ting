// codechi:test zit
//! Schema presence, conservative failures and the file-keyed memo define initialization.

mod integration {
    use super::super::{database_path, index_dir, is_initialized, remove_ting_entries_in, DiskEntryRemoval, RemovalReport};
    use crate::test_dir::TestDir;
    use crate::Store;
    use rusqlite::Connection;

    fn tableless(root: &TestDir) -> std::path::PathBuf {
        let path = database_path(root.path());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        Connection::open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE fixture(x); DROP TABLE fixture;")
            .unwrap();
        path
    }

    #[test]
    fn zit_foundation_new_initialized_closed_and_removed_states() {
        let root = TestDir::new("initialized-foundation");
        assert!(!is_initialized(root.path()));
        let store = Store::open_writer(&database_path(root.path())).unwrap();
        assert!(is_initialized(root.path()));
        drop(store);
        assert!(is_initialized(root.path()));
        assert_eq!(remove_ting_entries_in(&DiskEntryRemoval, root.path(), None), RemovalReport::default());
        assert!(!is_initialized(root.path()));
    }

    #[test]
    fn zit_rejects_a_missing_database_empty_short_foreign_tableless_or_directory_file() {
        let root = TestDir::new("initialized-invalid");
        let dir = index_dir(root.path());
        std::fs::write(&dir, b"not a directory").unwrap();
        assert!(!is_initialized(root.path()));
        std::fs::remove_file(&dir).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!is_initialized(root.path()));
        let db = database_path(root.path());
        for bytes in [vec![], vec![b'x'; 99], vec![b'x'; 4096]] {
            std::fs::write(&db, bytes).unwrap();
            assert!(!is_initialized(root.path()));
        }
        std::fs::remove_file(&db).unwrap();
        tableless(&root);
        assert!(!is_initialized(root.path()));
        std::fs::remove_file(&db).unwrap();
        std::fs::create_dir(&db).unwrap();
        assert!(!is_initialized(root.path()));
    }

    #[test]
    fn zit_memo_follows_an_in_place_schema_change_without_sleeping() {
        let root = TestDir::new("initialized-repair");
        let db = tableless(&root);
        assert!(!is_initialized(root.path()));
        let before = std::fs::metadata(&db).unwrap();
        drop(Store::open_writer(&db).unwrap());
        // No SQLite connection is alive while this fixture-only descriptor sets a distinct mtime.
        let stamp = before.modified().unwrap() + std::time::Duration::from_secs(10);
        std::fs::File::open(&db)
            .unwrap()
            .set_modified(stamp)
            .unwrap();
        assert!(is_initialized(root.path()));
    }

    #[test]
    fn zit_a_bare_nodes_table_without_a_store_version_is_not_initialized() {
        let root = TestDir::new("initialized-bare-nodes");
        let db = database_path(root.path());
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        Connection::open(&db)
            .unwrap()
            .execute_batch("CREATE TABLE nodes(x)")
            .unwrap();
        assert!(!is_initialized(root.path()));
    }

    // is_initialized and has_foreign_db_file each open a Kit connection against the held EXCLUSIVE lock,
    // waiting out READER_BUSY_TIMEOUT_SECS twice (about 10 s); has_schemaless_db hits the memo. The 5 s reader
    // busy timeout is kept because a shorter wait would turn a busy read into version 0.
    #[test]
    fn zit_an_exclusively_locked_tableless_database_is_unknown_not_proven_schemaless() {
        let root = TestDir::new("initialized-locked");
        let db = tableless(&root);
        let live = Connection::open(&db).unwrap();
        live.execute_batch("BEGIN EXCLUSIVE").unwrap();
        assert!(is_initialized(root.path()));
        assert!(!super::super::has_schemaless_db(root.path()));
        assert!(!super::super::has_foreign_db_file(root.path()));
        live.execute_batch("ROLLBACK").unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn zit_a_wal_database_without_creatable_shared_memory_remains_initialized() {
        use super::super::probe_schema::probe_schema;
        use super::super::schema_probe_result::SchemaProbeResult;
        use std::os::unix::fs::PermissionsExt;

        struct RestorePermissions(std::path::PathBuf, std::fs::Permissions);
        impl Drop for RestorePermissions {
            fn drop(&mut self) {
                let _ = std::fs::set_permissions(&self.0, self.1.clone());
            }
        }

        let source = TestDir::new("initialized-wal-source");
        let source_path = database_path(source.path());
        drop(Store::open_writer(&source_path).unwrap());
        let root = TestDir::new("initialized-no-shm");
        let dir = index_dir(root.path());
        std::fs::create_dir_all(&dir).unwrap();
        let path = database_path(root.path());
        std::fs::copy(&source_path, &path).unwrap();
        assert!(!dir.join("ccting.db-shm").exists());
        let restore = RestorePermissions(dir.clone(), std::fs::metadata(&dir).unwrap().permissions());
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        let sentinel = dir.join("permission-check");
        if std::fs::write(&sentinel, b"fixture").is_ok() {
            // Root and some filesystems ignore mode bits; this permission scenario cannot be enforced.
            drop(restore);
            std::fs::remove_file(sentinel).unwrap();
            eprintln!("permission scenario skipped: this process can write into mode 0555");
            return;
        }
        assert_eq!(probe_schema(&path), SchemaProbeResult::Unknown);
        assert!(is_initialized(root.path()));
        assert!(!super::super::has_schemaless_db(root.path()));
        assert!(!super::super::has_foreign_db_file(root.path()));
        assert!(!dir.join("ccting.db-shm").exists());
        drop(restore);
    }
}
