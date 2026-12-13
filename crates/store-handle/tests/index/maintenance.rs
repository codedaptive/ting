use crate::rows::node;
use crate::temp_dir::TempDir;
use store_handle::Store;
use store_kit::StoreError;
use store_types::StoreBatch;
use store_wal::TruncateOutcome;
#[test]
fn a_failed_vocab_hook_writes_nothing_and_a_retry_rebuilds_from_live_names() {
    let dir = TempDir::new("vocab");
    let db = Store::open_writer(&dir.index()).unwrap();
    let nodes = [node("a", "alpha", "a.rs", 1), node("b", "beta", "b.rs", 1)];
    db.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    db.clear_name_segment_vocab().unwrap();
    let failure = db.heal_segment_vocab_if_empty_before(|| Err(StoreError::ReadOnly));
    assert!(matches!(failure, Err(StoreError::ReadOnly)));
    assert!(db.name_segment_vocab_after(None, 10).unwrap().is_empty());
    assert!(db.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
    assert!(db.heal_segment_vocab_if_empty_before(|| panic!("already filled")).unwrap());
    assert_eq!(db.name_segment_vocab_after(None, 1).unwrap(), [("alpha".into(), "alpha".into())]);
    db.delete_file_rows("a.rs").unwrap();
    db.prune_name_segment_vocab().unwrap();
    assert_eq!(db.name_segment_vocab_after(None, 10).unwrap(), [("beta".into(), "beta".into())]);
}

#[test]
fn a_failed_bulk_window_restores_indexes_and_readers_cannot_open_it() {
    let dir = TempDir::new("bulk");
    let writer = Store::open_writer(&dir.index()).unwrap();
    let reader = Store::open_reader(&dir.index()).unwrap();
    assert!(matches!(reader.with_bulk_index_window::<()>(|_| panic!("reader ran")), Err(StoreError::ReadOnly)));
    assert!(matches!(reader.truncate_wal(), TruncateOutcome::Refused));
    let raw = rusqlite::Connection::open(dir.index()).unwrap();
    let indexes =
        || raw.query_row("SELECT count(*) FROM sqlite_master WHERE type='index'", [], |r| r.get::<_, i64>(0)).unwrap();
    let before = indexes();
    let error = writer.with_bulk_index_window::<()>(|db| {
        assert!(indexes() < before);
        db.write_batch(&StoreBatch { nodes: &[node("id", "Name", "x.rs", 1)], ..Default::default() })?;
        Err(StoreError::ReadOnly)
    });
    assert!(matches!(error, Err(StoreError::ReadOnly)));
    assert_eq!(indexes(), before);
    assert!(reader.node_by_id("id").unwrap().is_some());
}
