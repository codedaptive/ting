use graph_data::{IndexCompletion, StoreBatch};
use shared::test_support::TempDir;
use store_connection::Database;
use store_jobs::*;
use store_kit::StoreError;

#[test]
fn only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks() {
    let dir = TempDir::new("finish");
    let db = Database::open_writer(&dir.join("index.db")).unwrap();
    let batch = StoreBatch::default();
    finish_index_job_removing(&db, &batch, &[("old", "value")], &[], 1).unwrap();
    mark_copied_in(&db, 2).unwrap();
    begin_index_job(&db, 3).unwrap();
    let finish = |keys: &[&str]| finish_index_job_removing(&db, &batch, &[("next", "value")], keys, 4);
    assert!(matches!(finish(&["write_count"]), Err(StoreError::ReservedMetadataKey { .. })));
    assert!(matches!(finish(&["next"]), Err(StoreError::MetadataSetAndRemoved { .. })));
    assert_eq!(write_count(&db).unwrap(), 1);
    assert_eq!(own_completion(&db).unwrap(), IndexCompletion::Incomplete);
    assert!(copied_in(&db).unwrap());
    assert_eq!(store_reads::metadata(&db, "next").unwrap(), None);
    assert_eq!(finish(&["old"]).unwrap().1, 2);
    assert_eq!(store_reads::metadata(&db, "old").unwrap(), None);
    assert_eq!(store_reads::metadata(&db, "next").unwrap().as_deref(), Some("value"));
    assert!(!copied_in(&db).unwrap());
    assert_eq!(own_completion(&db).unwrap(), IndexCompletion::Complete);
}

#[test]
fn catch_up_preserves_the_job_count() {
    let dir = TempDir::new("catch-up");
    let db = Database::open_writer(&dir.join("index.db")).unwrap();
    assert_eq!(completion(&db).unwrap(), IndexCompletion::Unrecorded);
    assert_eq!(write_count(&db).unwrap(), 0);
    mark_copied_in(&db, 1).unwrap();
    record_caught_up(&db, &[("head", "new")], 2).unwrap();
    assert!(!copied_in(&db).unwrap());
    assert_eq!(store_reads::metadata(&db, "head").unwrap().as_deref(), Some("new"));
    assert_eq!(write_count(&db).unwrap(), 0);
    begin_index_job(&db, 3).unwrap();
    assert_eq!(completion(&db).unwrap(), IndexCompletion::Incomplete);
    finish_index_job_removing(&db, &Default::default(), &[], &[], 4).unwrap();
    assert_eq!(completion(&db).unwrap(), IndexCompletion::Complete);
}
