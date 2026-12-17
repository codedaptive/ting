// codechi:test zit
//! Memo keys contain the full path, mtime and size, without holding SQLite handles.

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
