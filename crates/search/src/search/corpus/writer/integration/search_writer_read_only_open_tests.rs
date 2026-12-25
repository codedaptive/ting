// codechi:test zit
use std::path::Path;

use persistence_kit::{SchemaDeclaration, Storage};

use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::search_kit_id::SEARCH_KIT_ID;
use crate::search::corpus::search_schema_version::SEARCH_SCHEMA_VERSION;
use crate::search::corpus::sidecar_storage::sidecar_storage;

fn assert_no_writer_files(dir: &Path) {
    for name in [
        "ccting-search.db-wal",
        "ccting-search.db-shm",
        "ccting-search-delta.db",
    ] {
        assert!(!dir.join(name).exists(), "{name} exists");
    }
}

/// After a read-only read: no delta file and no WAL frames. Store's `admit_existing` may leave an empty `-wal` and a
/// `-shm` beside a WAL-mode file (its own doc says so); those are store's, and an empty `-wal` holds no write.
fn assert_read_wrote_nothing(dir: &Path) {
    assert!(!dir.join("ccting-search-delta.db").exists(), "delta exists");
    let wal_len = std::fs::metadata(dir.join("ccting-search.db-wal")).map_or(0, |meta| meta.len());
    assert_eq!(wal_len, 0, "the read left WAL frames");
}

#[test]
fn zit_open_and_stamped_leave_a_current_sidecar_untouched() {
    let dir = TempDir::new("writer-read-only-current");
    let db = dir.join(DATABASE_FILENAME);
    let sidecar = dir.join("ccting-search.db");
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.rebuild(&[node("n1", "alpha", "a.ts")]).unwrap();
    writer.stamp_content_revision(42).unwrap();
    drop(writer);
    assert_no_writer_files(&dir.path);
    let bytes = std::fs::read(&sidecar).unwrap();
    let modified = std::fs::metadata(&sidecar).unwrap().modified().unwrap();

    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    assert_eq!(writer.stamped().unwrap(), Some(42));
    assert_eq!(writer.stamped_content_revision().unwrap(), Some(42));
    assert_read_wrote_nothing(&dir.path);
    drop(writer);
    assert_eq!(std::fs::read(&sidecar).unwrap(), bytes);
    assert_eq!(std::fs::metadata(&sidecar).unwrap().modified().unwrap(), modified);
    assert_read_wrote_nothing(&dir.path);
}

#[test]
fn zit_open_and_reads_with_no_sidecar_create_nothing() {
    let dir = TempDir::new("writer-read-only-missing");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    assert_eq!(writer.stamped().unwrap(), None);
    assert_eq!(writer.stamped_content_revision().unwrap(), None);
    assert!(!writer.needs_compact().unwrap());
    assert!(!dir.join("ccting-search.db").exists());
    assert_no_writer_files(&dir.path);
    drop(writer);
    assert!(!dir.join("ccting-search.db").exists());
    assert_no_writer_files(&dir.path);
}

#[test]
fn zit_stamped_refuses_a_newer_sidecar_created_after_open() {
    let dir = TempDir::new("writer-read-only-newer");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    let storage = sidecar_storage(&dir.join("ccting-search.db"), 1.0).unwrap();
    let newer = SchemaDeclaration::new(SEARCH_KIT_ID, SEARCH_SCHEMA_VERSION + 1, vec![]);
    storage.open(&newer).unwrap();
    drop(storage);
    let result = writer.stamped();
    assert!(result.is_err(), "newer sidecar must be refused: {result:?}");
    assert!(result.unwrap_err().contains("newer"));
}

#[test]
fn zit_needs_compact_reads_existing_sidecar_without_writing_wal_frames() {
    let dir = TempDir::new("writer-read-only-compact");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.rebuild(&[node("base", "alpha", "base.ts")]).unwrap();
    let nodes: Vec<_> = (0..1_001)
        .map(|i| node(&format!("n{i}"), "word", "delta.ts"))
        .collect();
    writer.begin().unwrap();
    writer.replace_file("delta.ts", &nodes).unwrap();
    writer.commit().unwrap();
    assert!(writer.needs_compact().unwrap());
    drop(writer);
    assert!(!dir.join("ccting-search.db-wal").exists());
    assert!(!dir.join("ccting-search.db-shm").exists());

    let writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    assert!(writer.needs_compact().unwrap());
    let wal_len = std::fs::metadata(dir.join("ccting-search.db-wal")).map_or(0, |meta| meta.len());
    assert_eq!(wal_len, 0, "the read left WAL frames");
}
