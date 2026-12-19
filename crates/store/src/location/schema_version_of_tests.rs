// codechi:test zit

use crate::test_dir::TestDir;
use crate::Store;

#[test]
fn missing_paths_and_directories_have_no_version() {
    let root = TestDir::new("schema-version-paths");
    let missing = root.join("missing.db");
    for (case, path) in [("missing", missing.as_path()), ("directory", root.path())] {
        assert_eq!(Store::schema_version_of(path), None, "{case}");
    }
    assert!(!missing.exists());
}

mod integration {
    use super::{Store, TestDir};
    use crate::database::kit_storage;
    use crate::schema::{store_schema, STORE_KIT_ID, STORE_SCHEMA_VERSION};
    use persistence_kit::{
        create_install_key, BackendConfiguration, EstateConfiguration, InstallKeyBackup, RowKey,
        SchemaDeclaration, SqliteStorage, Storage,
    };
    use rusqlite::Connection;
    use std::fs;

    #[test]
    fn zit_reads_only_recorded_store_versions() {
        let root = TestDir::new("schema-version-files");
        let current = root.join("current.db");
        let older = root.join("older.db");
        let newer = root.join("newer.db");
        let tableless = root.join("tableless.db");
        let foreign = root.join("foreign.db");
        drop(Store::open_writer(&current).unwrap());
        let mut schema = store_schema();
        schema.version = STORE_SCHEMA_VERSION - 1;
        kit_storage(&older, 1.0).unwrap().open(&schema).unwrap();
        kit_storage(&newer, 1.0)
            .unwrap()
            .open(&SchemaDeclaration::new(
                STORE_KIT_ID,
                STORE_SCHEMA_VERSION + 1,
                vec![],
            ))
            .unwrap();
        Connection::open(&tableless)
            .unwrap()
            .execute_batch("CREATE TABLE fixture(x); DROP TABLE fixture;")
            .unwrap();
        fs::write(&foreign, b"not a SQLite database").unwrap();

        let mut failures = Vec::new();
        for (path, expected) in [
            (current, Some(STORE_SCHEMA_VERSION)),
            (older, Some(STORE_SCHEMA_VERSION - 1)),
            (newer, Some(STORE_SCHEMA_VERSION + 1)),
            (tableless, None),
            (foreign, None),
        ] {
            let actual = Store::schema_version_of(&path);
            if actual != expected {
                failures.push((path, expected, actual));
            }
        }
        assert!(failures.is_empty(), "(path, expected, actual): {failures:?}");
    }

    #[test]
    fn zit_preserves_rollback_mode() {
        let root = TestDir::new("schema-version-rollback");
        let path = root.join("rollback.db");
        let wal = root.join("rollback.db-wal");
        drop(Store::open_writer(&path).unwrap());
        Connection::open(&path)
            .unwrap()
            .execute_batch("PRAGMA journal_mode=DELETE")
            .unwrap();
        assert_eq!(fs::read(&path).unwrap()[18..20], [1, 1]);
        assert!(!wal.exists());
        assert_eq!(Store::schema_version_of(&path), Some(STORE_SCHEMA_VERSION));
        assert_eq!(fs::read(&path).unwrap()[18..20], [1, 1]);
        assert!(!wal.exists());
    }

    #[test]
    fn zit_reads_an_encrypted_store_without_restoring_its_key() {
        let root = TestDir::new("schema-version-encrypted");
        let index = root.join("index");
        fs::create_dir(&index).unwrap();
        let path = index.join("ccting.db");
        let key = index.join("db.key");
        let backup = InstallKeyBackup::Directory(root.join("backup"));
        create_install_key(&index, &backup).unwrap();
        let backend = BackendConfiguration::Sqlite {
            path: path.to_str().unwrap().to_string(),
            busy_timeout_secs: 1.0,
        };
        SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend).with_install_key_backup(backup))
            .unwrap()
            .open(&store_schema())
            .unwrap();
        assert_ne!(&fs::read(&path).unwrap()[..16], b"SQLite format 3\0");
        assert_eq!(Store::schema_version_of(&path), Some(STORE_SCHEMA_VERSION));
        fs::remove_file(&key).unwrap();
        assert_eq!(Store::schema_version_of(&path), None);
        assert!(!key.exists());
    }
}
