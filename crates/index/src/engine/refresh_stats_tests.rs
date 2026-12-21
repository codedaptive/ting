// codechi:test rit
use super::engine_test_support::hand_store;
use super::refresh_stats::refresh_stats;
use ::source_files::SourceStat;
use ::shared::{ExtractionError, FileRecord, Language, Severity};
use ::store::{Store, StoreBatch};

fn record(path: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: format!("hash of {path}"),
        language: Language::Rust,
        size: 10,
        modified_at: 100,
        indexed_at: 7,
        node_count: 3,
        errors: Some(vec![ExtractionError {
            message: "a parse warning".into(),
            file_path: Some(path.into()),
            line: Some(2),
            column: None,
            severity: Severity::Warning,
            code: None,
        }]),
        test_level: None,
        generated: Some(true),
    }
}

fn stored(store: &Store, path: &str) -> FileRecord {
    store.file_by_path(path).unwrap().unwrap()
}

fn seeded(name: &str) -> (::repo_state::git::test_dir::TestDir, Store) {
    let (dir, store) = hand_store(name, &[], &[]);
    let records = [record("a.rs"), record("b.rs"), record("c.rs")];
    store.write_batch(&StoreBatch { files: &records, ..StoreBatch::default() }).unwrap();
    (dir, store)
}

#[test]
fn rit_only_size_mtime_and_the_read_stamp_change_in_one_write_and_a_missing_record_is_skipped() {
    let (_dir, store) = seeded("refresh-stats");
    let revision = store.revision().unwrap();
    let stats = [
        ("a.rs".to_string(), SourceStat { size: 20, modified_at: 200 }),
        ("missing.rs".to_string(), SourceStat { size: 1, modified_at: 1 }),
        ("b.rs".to_string(), SourceStat { size: 30, modified_at: 300 }),
    ];
    assert_eq!(refresh_stats(&store, &stats, 9, &|| false).unwrap(), 2);
    assert_eq!(stored(&store, "a.rs"), FileRecord { size: 20, modified_at: 200, indexed_at: 9, ..record("a.rs") });
    assert_eq!(stored(&store, "b.rs"), FileRecord { size: 30, modified_at: 300, indexed_at: 9, ..record("b.rs") });
    assert_eq!(stored(&store, "c.rs"), record("c.rs"), "a record not listed is untouched");
    assert!(store.file_by_path("missing.rs").unwrap().is_none(), "a missing record is not created");
    assert_eq!(store.revision().unwrap(), revision + 1, "one write transaction");
}

#[test]
fn an_empty_list_writes_nothing() {
    let (_dir, store) = seeded("refresh-stats-empty");
    let revision = store.revision().unwrap();
    assert_eq!(refresh_stats(&store, &[], 9, &|| false).unwrap(), 0);
    assert_eq!(store.revision().unwrap(), revision);
    assert_eq!(stored(&store, "a.rs"), record("a.rs"));
}

#[test]
fn rit_only_missing_records_refresh_nothing() {
    let (_dir, store) = seeded("refresh-stats-missing");
    let stats = [("missing.rs".to_string(), SourceStat { size: 1, modified_at: 1 })];
    assert_eq!(refresh_stats(&store, &stats, 9, &|| false).unwrap(), 0);
    assert_eq!(store.all_files().unwrap(), vec![record("a.rs"), record("b.rs"), record("c.rs")]);
}

#[test]
fn rit_stop_during_refresh_discards_the_whole_batch() {
    let (_dir, store) = seeded("refresh-stats-stop");
    let revision = store.revision().unwrap();
    let stats = ["a.rs", "b.rs"].map(|path| (path.to_string(), SourceStat { size: 20, modified_at: 200 }));
    let seen = std::cell::Cell::new(false);
    assert_eq!(refresh_stats(&store, &stats, 9, &|| seen.replace(true)).unwrap(), 0);
    assert_eq!(store.revision().unwrap(), revision);
}
