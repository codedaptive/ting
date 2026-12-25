// codechi:test zit
use std::path::Path;

use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::{kit_hits, node};
use crate::search::corpus::SearchReader;

fn assert_no_delta(dir: &Path) {
    for name in [
        "ccting-search-delta.db",
        "ccting-search-delta.db-wal",
        "ccting-search-delta.db-shm",
    ] {
        assert!(!dir.join(name).exists(), "{name} exists");
    }
}

fn phrase_ids(db: &Path, term: &str) -> Vec<String> {
    SearchReader::open(&search_index_file_path(db))
        .unwrap()
        .unwrap()
        .phrase_matches(&[term.to_string()], false)
        .unwrap()
        .ids
}

#[test]
fn zit_open_and_drop_without_a_write_creates_no_delta() {
    let dir = TempDir::new("lazy-delta-open");
    drop(SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap());
    assert_no_delta(&dir.path);
}

#[test]
fn zit_aborted_batch_and_stamp_create_no_delta() {
    let dir = TempDir::new("lazy-delta-abort");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.begin().unwrap();
    writer.stamp(42).unwrap();
    writer.stamp_content_revision(43).unwrap();
    assert_eq!(writer.stamped().unwrap(), None);
    assert_eq!(writer.stamped_content_revision().unwrap(), None);
    assert!(!writer.needs_compact().unwrap());
    writer.abort_batch();
    assert_no_delta(&dir.path);
    drop(writer);
    assert_no_delta(&dir.path);
}

#[test]
fn zit_first_commit_creates_delta_and_reader_finds_node() {
    let dir = TempDir::new("lazy-delta-commit");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.begin().unwrap();
    writer.replace_file("a.ts", &[node("n1", "alpha", "a.ts")]).unwrap();
    writer.commit().unwrap();
    assert!(dir.join("ccting-search-delta.db").is_file());
    assert_eq!(phrase_ids(&db, "alpha"), ["n1"]);
}

#[test]
fn zit_rebuild_without_delta_does_not_create_one() {
    let dir = TempDir::new("lazy-delta-rebuild-empty");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.rebuild(&[node("base1", "alpha", "a.ts")]).unwrap();
    assert_no_delta(&dir.path);
    assert_eq!(phrase_ids(&db, "alpha"), ["base1"]);
}

#[test]
fn zit_rebuild_clears_existing_delta_after_reopening_writer() {
    let dir = TempDir::new("lazy-delta-rebuild-existing");
    let db = dir.join(DATABASE_FILENAME);
    let delta = dir.join("ccting-search-delta.db");
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.begin().unwrap();
    writer.replace_file("a.ts", &[node("sync1", "syncedonly", "a.ts")]).unwrap();
    writer.commit().unwrap();
    assert_eq!(phrase_ids(&db, "syncedonly"), ["sync1"]);
    drop(writer);

    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.rebuild(&[node("base1", "alpha", "b.ts")]).unwrap();
    assert!(phrase_ids(&db, "syncedonly").is_empty());
    assert!(kit_hits(&delta, "syncedonly").is_empty());
    assert_eq!(phrase_ids(&db, "alpha"), ["base1"]);
}
