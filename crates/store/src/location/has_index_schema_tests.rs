// codechi:test zit

mod integration {
    use super::super::{database_path, is_initialized};
    use crate::test_dir::TestDir;
    use crate::Store;
    use std::path::Path;
    use std::time::SystemTime;

    fn stamp_file(path: &Path, stamp: SystemTime) {
        // Fixtures are closed before changing their metadata; no live SQLite lock can be lost.
        std::fs::File::open(path)
            .unwrap()
            .set_modified(stamp)
            .unwrap();
    }

    #[test]
    fn zit_a_schema_written_only_to_the_wal_invalidates_a_memoized_false() {
        let root = TestDir::new("schema-memo-wal");
        let path = database_path(root.path());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let connection = rusqlite::Connection::open(&path).unwrap();
        connection
            .execute_batch(
                "PRAGMA journal_mode=WAL; CREATE TABLE fixture(x); DROP TABLE fixture; PRAGMA wal_checkpoint(TRUNCATE);",
            )
            .unwrap();
        connection.close().unwrap();
        assert!(std::fs::metadata(&path).unwrap().len() >= 100);
        assert!(!is_initialized(root.path()));
        let before = std::fs::metadata(&path).unwrap();
        let store = Store::open_writer(&path).unwrap();
        let after = std::fs::metadata(&path).unwrap();
        assert_eq!(before.modified().unwrap(), after.modified().unwrap());
        assert_eq!(before.len(), after.len());
        let wal = super::super::sidecar_path::sidecar_path(&path, "-wal");
        assert!(std::fs::metadata(&wal).unwrap().len() > 0);
        assert!(
            is_initialized(root.path()),
            "a schema written only to the WAL must invalidate the memoized false"
        );
        drop(store);
    }

    #[test]
    fn zit_unchanged_keys_are_reused_and_path_mtime_and_size_each_change_the_answer() {
        let root = TestDir::new("schema-memo");
        let other = TestDir::new("schema-memo-other");
        let path = database_path(root.path());
        let schema = database_path(other.path());
        let stamp = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        std::fs::create_dir_all(schema.parent().unwrap()).unwrap();
        drop(Store::open_writer(&schema).unwrap());
        stamp_file(&schema, stamp);
        // Not a store, and the store's size, so only the path tells the two keys apart.
        let store_len = std::fs::metadata(&schema).unwrap().len();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, vec![b'x'; usize::try_from(store_len).unwrap()]).unwrap();
        stamp_file(&path, stamp);
        assert_ne!(store_len, 4096, "the last step needs a different size");
        assert_eq!(
            std::fs::metadata(&path).unwrap().len(),
            std::fs::metadata(&schema).unwrap().len()
        );
        assert!(!is_initialized(root.path()));
        assert!(
            is_initialized(other.path()),
            "same mtime and size, distinct path"
        );
        std::fs::copy(&schema, &path).unwrap();
        stamp_file(&path, stamp);
        assert!(
            !is_initialized(root.path()),
            "unchanged key reuses the memo"
        );
        let later = stamp + std::time::Duration::from_secs(1);
        stamp_file(&path, later);
        assert!(
            is_initialized(root.path()),
            "mtime invalidates equal-size contents"
        );
        std::fs::write(&path, vec![b'x'; 4096]).unwrap();
        stamp_file(&path, later);
        assert!(
            !is_initialized(root.path()),
            "size invalidates equal-mtime contents"
        );
    }
}
