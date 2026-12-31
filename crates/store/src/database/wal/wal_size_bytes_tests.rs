// codechi:test zit
//! `Store::wal_size_bytes`: Kit statistics agree with the store's `-wal` file length after writes.

mod integration {
    use super::super::test_wal::wal_path;
    use crate::database::test_store::seeded;

    #[test]
    fn zit_is_the_stores_wal_length_after_writes() {
        let (_dir, store) = seeded("wal-size-bytes");
        let expected = std::fs::metadata(wal_path(store.path())).unwrap().len();
        assert!(expected > 0);
        assert_eq!(store.wal_size_bytes(), expected);
    }
}
