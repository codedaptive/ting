// codechi:test rit
use ::shared::test_support::TempDir;

use super::stat_index::stat_index;

#[test]
fn reads_the_database_and_its_wal_and_missing_files_as_empty() {
    let dir = TempDir::new("stat-index");
    let db = dir.join(::store::location::DATABASE_FILENAME);
    let missing = stat_index(&db);
    assert_eq!((missing.db_bytes, missing.db_modified_ms), (0, None));
    assert_eq!((missing.wal_bytes, missing.wal_modified_ms), (0, None));
    std::fs::write(&db, b"12345").unwrap();
    std::fs::write(dir.join(&format!("{}-wal", ::store::location::DATABASE_FILENAME)), b"12").unwrap();
    let stat = stat_index(&db);
    assert_eq!((stat.db_bytes, stat.wal_bytes), (5, 2));
    assert!(stat.db_modified_ms.is_some() && stat.wal_modified_ms.is_some());
}
