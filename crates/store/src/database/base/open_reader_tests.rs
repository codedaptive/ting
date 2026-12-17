// codechi:test zit
//! `Store::open_reader`: no file is no index; NOTADB or a missing store version yields version 0;
//! other Kit constructor failures are unreadable, except retryable contention; a rollback-mode store opens; an
//! overlay at another schema version still needs its base.

mod integration {
    use crate::database::test_store::reference;
    use crate::database::test_store::seeded;
    use crate::database::Store;
    use crate::database::StoreBatch;
    use crate::database::StoreError;
    use crate::schema::STORE_SCHEMA_VERSION;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_a_missing_file_is_no_index_and_is_not_created() {
        let dir = TestDir::new("reader-missing");
        let path = dir.join("ccting.db");
        assert!(matches!(
            Store::open_reader(&path),
            Err(StoreError::NoIndex { .. })
        ));
        assert!(!path.exists());
    }

    // The Kit's connection may switch these files to WAL (a known difference from the fork): only the answer is pinned.
    #[test]
    fn zit_an_empty_file_and_a_rollback_mode_sqlite_file_without_a_store_are_version_zero() {
        let dir = TestDir::new("reader-foreign");
        std::fs::write(dir.join("empty.db"), b"").expect("write");
        rusqlite::Connection::open(dir.join("tableless.db"))
            .unwrap()
            .execute_batch("CREATE TABLE fixture(x); DROP TABLE fixture;")
            .unwrap();
        rusqlite::Connection::open(dir.join("rollback.db"))
            .unwrap()
            .execute_batch("CREATE TABLE fixture(x); INSERT INTO fixture VALUES (1);")
            .unwrap();
        for name in ["empty.db", "tableless.db", "rollback.db"] {
            assert!(
                matches!(
                    Store::open_reader(&dir.join(name)),
                    Err(StoreError::SchemaVersion {
                        found: 0,
                        expected: STORE_SCHEMA_VERSION
                    })
                ),
                "{name}"
            );
        }
    }

    #[test]
    fn zit_an_overlay_at_another_schema_version_needs_its_base() {
        use crate::schema::{store_schema, LAYER_KIND_KEY, LAYER_KIND_OVERLAY, STORE_KIT_ID};
        use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};

        let dir = TestDir::new("reader-old-overlay");
        let path = dir.join("overlay.db");
        let kit = SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), BackendConfiguration::Sqlite {
            path: path.to_str().unwrap().to_string(), busy_timeout_secs: 1.0,
        })).unwrap();
        let mut schema = store_schema();
        schema.version = 4;
        schema.tables.iter_mut().find(|table| table.name == "nodes").unwrap().columns.retain(|column| column.name != "row_id");
        schema.tables.retain(|table| table.name != "name_segment_vocab");
        schema.migrations.retain(|step| step.to_version <= 4);
        kit.open(&schema).unwrap();
        let raw = rusqlite::Connection::open(&path).unwrap();
        raw.execute("INSERT INTO project_metadata (key,value,updated_at) VALUES (?1,?2,1)", [LAYER_KIND_KEY, LAYER_KIND_OVERLAY]).unwrap();
        drop(raw);

        let error = Store::open_reader(&path).err().expect("overlay needs its base");
        assert_eq!(kit.current_schema_version_for(STORE_KIT_ID).unwrap(), 4);
        assert!(matches!(&error, StoreError::OverlayNeedsBase { path: error_path } if error_path == &path), "{error:?}");
    }

    #[test]
    fn zit_a_file_that_is_not_sqlite_is_version_zero() {
        let dir = TestDir::new("reader-not-sqlite");
        for (name, bytes) in [
            ("text.db", b"not SQLite".to_vec()),
            ("filler.db", vec![b'x'; 4096]),
        ] {
            let path = dir.join(name);
            std::fs::write(&path, &bytes).expect("write");
            assert!(
                matches!(
                    Store::open_reader(&path),
                    Err(StoreError::SchemaVersion {
                        found: 0,
                        expected: STORE_SCHEMA_VERSION
                    })
                ),
                "{name}"
            );
        }
    }

    // Known difference from the fork: the Kit's connection fails on this file with a SQLite error that is neither
    // NOTADB nor busy, and the reader reports that as unreadable rather than as version 0.
    #[test]
    fn zit_a_store_with_a_corrupt_first_page_is_unreadable() {
        let dir = TestDir::new("reader-corrupt");
        let path = dir.join("corrupt.db");
        drop(Store::open_writer(&path).unwrap());
        let mut bytes = std::fs::read(&path).unwrap();
        // Page one's b-tree begins after the 100-byte database header; zero is not a b-tree page type.
        bytes[100] = 0;
        std::fs::write(&path, &bytes).unwrap();
        let fixture = crate::database::base::kit_storage::kit_storage(&path, 1.0)
            .err()
            .expect("the Kit's connection fails on the corrupt fixture")
            .to_string();
        assert!(
            fixture.contains("malformed") && !fixture.contains("file is not a database"),
            "fixture error: {fixture}"
        );
        let error = Store::open_reader(&path)
            .err()
            .expect("a corrupt store is refused");
        assert!(
            matches!(error, StoreError::Unreadable { .. }),
            "{error:?}"
        );
    }

    // The Kit's connection switches this rollback-mode store to WAL so the reader can open it.
    #[test]
    fn zit_a_rollback_mode_store_at_the_current_version_opens() {
        let dir = TestDir::new("reader-rollback-store");
        let path = dir.join("store.db");
        drop(Store::open_writer(&path).unwrap());
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch("PRAGMA journal_mode=DELETE")
            .unwrap();
        assert_eq!(std::fs::read(&path).unwrap()[18..20], [1, 1], "fixture is rollback mode");
        let reader = Store::open_reader(&path).expect("open a rollback-mode store");
        assert_eq!(reader.counts().expect("counts").nodes, 0);
    }

    // Waits out the reader's 5 s busy timeout, which is what it pins.
    #[test]
    fn zit_contention_past_the_readers_busy_timeout_is_a_retryable_kit_error() {
        use std::time::Duration;
        use std::time::Instant;

        let dir = TestDir::new("reader-busy");
        let path = dir.join("exclusive.db");
        drop(Store::open_writer(&path).unwrap());
        let exclusive = rusqlite::Connection::open(&path).unwrap();
        exclusive
            .execute_batch("PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE;")
            .unwrap();
        let started = Instant::now();
        let error = Store::open_reader(&path)
            .err()
            .expect("an exclusive connection holds the reader off");
        let waited = started.elapsed();
        assert!(matches!(error, StoreError::Kit(_)), "{error:?}");
        assert!(error.is_busy(), "{error:?}");
        assert!(
            waited >= Duration::from_secs(4),
            "returned after {waited:?}, before the reader's busy timeout"
        );
    }

    #[cfg(unix)]
    #[test]
    fn zit_a_file_without_read_permission_is_unreadable() {
        use std::os::unix::fs::PermissionsExt;

        let dir = TestDir::new("reader-permission");
        let path = dir.join("unreadable.db");
        std::fs::write(&path, b"not SQLite").unwrap();
        let permissions = std::fs::metadata(&path).unwrap().permissions();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o0)).unwrap();
        let result = Store::open_reader(&path);
        std::fs::set_permissions(&path, permissions).unwrap();
        assert!(matches!(result, Err(StoreError::Unreadable { .. })));
        assert_eq!(std::fs::read(&path).unwrap(), b"not SQLite");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    // Linux permits this fixture; macOS filesystems reject the name before a reader can open it.
    #[cfg(target_os = "linux")]
    #[test]
    fn zit_a_wal_database_at_a_non_utf8_path_keeps_the_invalid_path_error() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;

        let dir = TestDir::new("reader-non-utf8");
        let original = dir.join("original.db");
        drop(Store::open_writer(&original).unwrap());
        let path = dir
            .path()
            .join(OsString::from_vec(b"invalid-\xff.db".to_vec()));
        std::fs::rename(&original, &path).unwrap();
        let before = std::fs::read(&path).unwrap();
        assert!(matches!(
            Store::open_reader(&path),
            Err(StoreError::InvalidPath { .. })
        ));
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn zit_reads_what_the_writer_committed_and_refuses_every_write() {
        let (_dir, writer) = seeded("reader-reads");
        let reader = Store::open_reader(writer.path()).expect("open a reader");
        assert_eq!(reader.counts().expect("counts").nodes, 3);
        let references = [reference("a1", "x", "a.ts")];
        let batch = StoreBatch {
            references: &references,
            ..StoreBatch::default()
        };
        assert!(matches!(
            reader.write_batch(&batch),
            Err(StoreError::ReadOnly)
        ));
        assert!(matches!(
            reader.park_references(&references),
            Err(StoreError::ReadOnly)
        ));
        assert!(matches!(
            reader.set_metadata("k", "v", 1),
            Err(StoreError::ReadOnly)
        ));
        assert!(matches!(
            reader.delete_file_rows("a.ts"),
            Err(StoreError::ReadOnly)
        ));
        assert_eq!(reader.counts().expect("counts").pending_references, 1);
    }
}
