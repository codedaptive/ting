// codechi:test zit
use super::write_cold_files;
use crate::database::test_store::{file, writer};
use crate::schema::COLD_WRITE_INDEXES;
use crate::{LayeredStore, Store, StoreBatch, StoreError};

fn counters(store: &Store) -> (u64, u64) {
    (store.content_revision().unwrap(), store.revision().unwrap())
}

fn merge_file(store: &Store, path: &str) -> Result<usize, StoreError> {
    store.merge_cold_shard(|shard| write_cold_files(shard, &[file(path, path)]))
}

fn committed_paths(db: &rusqlite::Connection) -> Vec<String> {
    let mut statement = db.prepare("SELECT path FROM files ORDER BY path").unwrap();
    let paths = statement.query_map([], |row| row.get(0)).unwrap();
    paths.collect::<Result<_, _>>().unwrap()
}

#[test]
fn commits_its_rows_and_both_counters_in_one_commit() {
    let (_dir, plain) = writer("merge-cold-counters");
    merge_file(&plain, "a.ts").unwrap();
    let before = counters(&plain);
    merge_file(&plain, "b.ts").unwrap();
    assert_eq!(counters(&plain), (before.0 + 1, before.1 + 1), "plain: each counter once");

    let reader = Store::open_reader(plain.path()).unwrap();
    assert_eq!(reader.file_paths().unwrap(), ["a.ts", "b.ts"]);
    let db = rusqlite::Connection::open(plain.path()).unwrap();
    db.execute_batch(
        "CREATE TRIGGER refuse_revision_insert BEFORE INSERT ON project_metadata WHEN NEW.key = 'revision' \
         BEGIN SELECT RAISE(ABORT, 'refused'); END; \
         CREATE TRIGGER refuse_revision_update BEFORE UPDATE ON project_metadata WHEN NEW.key = 'revision' \
         BEGIN SELECT RAISE(ABORT, 'refused'); END;",
    )
    .unwrap();
    let before = counters(&plain);
    assert!(merge_file(&plain, "c.ts").is_err());
    assert_eq!(reader.file_paths().unwrap(), committed_paths(&db), "the reader's memo against the committed rows");
    assert_eq!(committed_paths(&db), ["a.ts", "b.ts"]);
    assert_eq!(counters(&plain), before);

    let (dir, base) = writer("merge-cold-overlay-counters");
    let overlay = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
    overlay.write_batch(&StoreBatch { files: &[file("a.ts", "ha")], ..StoreBatch::default() }).unwrap();
    let before = counters(&overlay);
    merge_file(&overlay, "b.ts").unwrap();
    assert_eq!(counters(&overlay), (before.0 + 1, before.1 + 1), "overlay: each counter once");
    assert_eq!(overlay.file_paths().unwrap(), ["a.ts", "b.ts"]);
}

#[test]
fn creates_and_preserves_content_epoch_across_merges() {
    use rusqlite::OptionalExtension;

    let (_dir, store) = writer("merge-cold-epoch");
    store.set_metadata("content_revision", "40", 0).unwrap();
    let db = rusqlite::Connection::open(store.path()).unwrap();
    db.execute("DELETE FROM project_metadata WHERE key = ?1", [crate::schema::CONTENT_EPOCH_KEY]).unwrap();
    let epoch = || -> Option<String> {
        db.query_row("SELECT value FROM project_metadata WHERE key = ?1", [crate::schema::CONTENT_EPOCH_KEY], |row| row.get(0))
            .optional()
            .unwrap()
    };

    merge_file(&store, "a.ts").unwrap();
    let revision = counters(&store).0;
    assert_eq!(revision, 41);
    let first = epoch();
    assert!(first.is_some(), "cold merge must create content_epoch");
    let first = first.unwrap();
    let prefix = format!("{revision}-");
    assert!(first.starts_with(&prefix), "unexpected epoch: {first}");
    let suffix = &first[prefix.len()..];
    assert_eq!(suffix.len(), 16);
    assert!(suffix.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)));

    merge_file(&store, "b.ts").unwrap();
    assert_eq!(counters(&store).0, revision + 1);
    assert_eq!(epoch(), Some(first));
}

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
