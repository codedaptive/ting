// codechi:test zit
//! `storage_wal_bytes`: the WAL length a Kit connection's stats give, checked against the `-wal` file's length.

mod integration {
    use super::super::storage_wal_bytes::storage_wal_bytes;
    use super::super::test_wal::{holder, wal_len, MIB};
    use crate::database::base::kit_storage::kit_storage;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_a_fresh_database_has_no_wal_bytes() {
        let dir = TestDir::new("storage-wal-bytes-fresh");
        let path = dir.join("index.db");
        let storage = kit_storage(&path, 2.0).unwrap();
        assert_eq!(wal_len(&path), 0);
        assert_eq!(storage_wal_bytes(&storage), 0);
    }

    #[test]
    fn zit_is_the_wal_files_length_after_writes() {
        let dir = TestDir::new("storage-wal-bytes-writes");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB / 4);
        let storage = kit_storage(&path, 2.0).unwrap();
        let expected = wal_len(&path);
        assert!(expected >= MIB / 4);
        assert_eq!(storage_wal_bytes(&storage), expected);
    }
}
