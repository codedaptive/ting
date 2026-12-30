// codechi:test zit
use super::remove_store_file_remnants;
use crate::test_dir::TestDir;

#[test]
fn removes_only_the_named_stores_search_tiers_and_sqlite_side_files() {
    for (name, directory, kept) in [
        ("named.db-wal", false, false),
        ("named.db-shm", false, false),
        ("named.db-journal", false, false),
        ("named.search.db", false, false),
        ("named.search.db-journal", false, false),
        ("named.search-delta.db", false, false),
        ("named.search-delta.db-wal", false, false),
        ("named.search-base-9.db", false, false),
        ("named.search-base-9.db-shm", false, false),
        ("named.search.db", true, true),
        ("named.db", false, true),
        ("other.search.db", false, true),
        ("other.db-wal", false, true),
        ("named.db.bak", false, true),
        ("named.db-wal-shm", false, true),
    ] {
        let dir = TestDir::new("store-remnants");
        let path = dir.join(name);
        if directory {
            std::fs::create_dir(&path).unwrap();
        } else {
            std::fs::write(&path, b"x").unwrap();
        }
        remove_store_file_remnants(&dir.join("named.db")).unwrap();
        assert_eq!(path.try_exists().unwrap(), kept, "{name}, directory={directory}");
    }
}
