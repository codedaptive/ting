use crate::rows::{call, file, node, reference};
use crate::temp_dir::TempDir;
use graph_data::{IndexCompletion, StoreBatch};
use shared_model::EdgeKind;
use std::time::Duration;
use store_handle::{database, from_database, Store};
use store_kit::StoreError;

#[test]
fn metadata_and_copy_state() {
    let dir = TempDir::new("copy-state");
    let path = dir.index();
    assert!(matches!(Store::open_reader(&path), Err(StoreError::NoIndex { .. })));
    let db = store_connection::Database::open_writer(&path).unwrap();
    let store = from_database(db);
    assert_eq!(database(&store).path, path);
    assert_eq!(store.path(), path);
    store.mark_copied_in(1).unwrap();
    assert!(store.copied_in().unwrap());
    store.record_caught_up(&[("key", "value")], 2).unwrap();
    assert!(!store.copied_in().unwrap());
    assert_eq!(store.metadata("key").unwrap().as_deref(), Some("value"));
    assert_eq!(store.write_count().unwrap(), 0);
    store.finish_index_job_removing(&StoreBatch::default(), &[], &["key"], 3).unwrap();
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.metadata("key").unwrap(), None);
    store.fold_wal().unwrap();
    store.close().unwrap();
}

#[test]
fn reads_specific_to_one_database() {
    let dir = TempDir::new("specific-reads");
    let store = Store::open_writer_with_busy_timeout(&dir.index(), Duration::from_secs(1)).unwrap();
    assert!(store.is_name_segment_vocab_empty().unwrap());
    assert!(store.generated_paths_among(&[]).unwrap().is_empty());
    let mut generated = file("b.rs", "b");
    generated.generated = Some(true);
    let mut import = call("a", "b", None);
    import.kind = EdgeKind::Imports;
    let r = reference("a", "pkg.run", "a.rs");
    let batch = StoreBatch {
        nodes: &[node("a", "alpha", "a.rs", 1), node("b", "beta", "b.rs", 1)],
        files: &[file("a.rs", "a"), generated],
        edges: &[import],
        references: &[r.clone()],
    };
    store.write_batch_with_metadata(&batch, &[("copy", "yes")], 1).unwrap();
    assert_eq!(store.metadata("copy").unwrap().as_deref(), Some("yes"));
    let selected = store.generated_paths_among(&["a.rs", "b.rs", "b.rs", "unknown"]).unwrap();
    assert_eq!(selected, ["b.rs".to_owned()].into());
    assert_eq!(store.imports_into("b", "").unwrap()[0].file_path, "a.rs");
    assert!(store.imports_into("b", "a.rs").unwrap().is_empty());
    assert!(store.references_from_nodes(&["a"], &[]).unwrap().is_empty());
    let rows = store.references_from_nodes(&["a", "a"], &[r.reference_kind]).unwrap();
    assert_eq!(rows.len(), 1);
    store.park_references(&rows).unwrap();
    assert!(store.failed_references_with_full_name(&["run"]).unwrap().is_empty());
    assert_eq!(store.failed_references_with_full_name(&["pkg.run"]).unwrap()[0].0, rows[0]);
    assert!(!store.is_name_segment_vocab_empty().unwrap());
    store.clear_name_segment_vocab().unwrap();
    assert!(store.is_name_segment_vocab_empty().unwrap());
}
