use crate::rows::{file, node};
use crate::temp_dir::TempDir;
use graph_data::{IndexCompletion, StoreBatch};
use std::panic::{catch_unwind, AssertUnwindSafe};
use store_handle::Store;
use store_kit::StoreError;
#[test]
fn file_stats_move_only_the_write_revision_and_content_moves_once_per_batch() {
    let dir = TempDir::new("file-stats");
    let writer = Store::open_writer(&dir.index()).unwrap();
    let reader = Store::open_reader(&dir.index()).unwrap();
    let mut record = file("a.rs", "hash");
    let save = |row| writer.write_batch(&StoreBatch { files: &[row], ..Default::default() }).unwrap();
    save(record.clone());
    let rev = reader.revision().unwrap();
    let content = reader.content_revision().unwrap();
    record.size += 1;
    record.modified_at += 1;
    save(record.clone());
    assert_eq!(reader.file_by_path("a.rs").unwrap(), Some(record.clone()));
    assert_eq!(reader.revision().unwrap(), rev + 1);
    writer.set_metadata("marker", "abc", 1).unwrap();
    assert_eq!(reader.content_revision().unwrap(), content);
    record.content_hash = "changed".into();
    writer
        .write_batch(&StoreBatch { files: &[record], nodes: &[node("id", "Name", "a.rs", 1)], ..Default::default() })
        .unwrap();
    assert_eq!(reader.content_revision().unwrap(), content + 1);
}
#[test]
fn interrupted_cold_builds_preserve_commits_and_allow_the_next_job() {
    let dir = TempDir::new("interrupted");
    let writer = Store::open_writer(&dir.index()).unwrap();
    let reader = Store::open_reader(&dir.index()).unwrap();
    assert!(matches!(reader.with_cold_build::<()>(|_| panic!("reader ran")), Err(StoreError::ReadOnly)));
    let level = |store: &Store| store_handle::database(store).storage().synchronous_level().unwrap();
    let normal = level(&writer);
    assert_ne!(normal, 0);
    let failure = writer.with_cold_build::<()>(|db| {
        assert_eq!(level(db), 0);
        assert_eq!(level(&reader), normal);
        db.write_batch(&StoreBatch { files: &[file("a.rs", "h")], ..Default::default() })?;
        Err(StoreError::ReadOnly)
    });
    assert!(matches!(failure, Err(StoreError::ReadOnly)));
    assert_eq!(level(&writer), normal);
    assert_eq!(writer.completion().unwrap(), IndexCompletion::Incomplete);
    assert!(writer.file_by_path("a.rs").unwrap().is_some());
    writer.finish_index_job(&StoreBatch::default(), &[], 1).unwrap();
    let unwind = catch_unwind(AssertUnwindSafe(|| writer.with_cold_build::<()>(|_| panic!("interrupted"))));
    assert!(unwind.is_err());
    assert_eq!(level(&writer), normal);
    assert_eq!(writer.completion().unwrap(), IndexCompletion::Incomplete);
    writer.with_cold_build(|db| {
        assert_eq!(level(db), 0);
        db.finish_index_job(&StoreBatch::default(), &[], 2)
    }).unwrap();
    assert_eq!(level(&writer), normal);
    assert_eq!(writer.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(writer.wal_size_bytes(), 0);
}
