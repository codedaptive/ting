// codechi:test zit
use super::write_cold_files;
use crate::database::test_store::{file, writer};
use crate::schema::COLD_WRITE_INDEXES;
use crate::StoreError;

#[test]
fn cleans_up_and_only_merges_a_successful_fill() {
    let (_dir, store) = writer("merge-cold");
    store.set_metadata("content_revision", "40", 0).unwrap();
    let path = store.path().with_extension("db.cold.shard");
    let db = rusqlite::Connection::open(store.path()).unwrap();
    for (fail, revision, rows) in [(true, 40, 0), (false, 41, 1)] {
        std::fs::write(&path, b"abandoned").unwrap();
        let result = store.merge_cold_shard(|shard| {
            write_cold_files(shard, &[file("a.ts", "ha")])?;
            if fail {
                return Err(StoreError::ReadOnly);
            }
            Ok(7)
        });
        if fail {
            assert!(matches!(result, Err(StoreError::ReadOnly)));
        } else {
            assert_eq!(result.unwrap(), 7);
        }
        assert!(!path.exists());
        assert_eq!(store.content_revision().unwrap(), revision);
        assert_eq!(db.query_row("SELECT count(*) FROM files WHERE path='a.ts'", [], |row| row.get::<_, i64>(0)).unwrap(), rows);
        for name in COLD_WRITE_INDEXES {
            let found: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='index' AND name=?1)", [name], |row| row.get(0)).unwrap();
            assert!(found, "{name}");
        }
    }
}
