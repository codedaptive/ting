// codechi:test zit
use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::node;

#[test]
fn zit_an_aborted_batch_keeps_nothing_and_ends_the_batch() {
    let dir = TempDir::new("writer-abort");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("a.ts", &[node("n1", "dropped", "a.ts")])
        .unwrap();
    writer.abort_batch();
    assert!(writer.batch.is_none());
    assert!(docs_of(&writer.sidecar).is_empty());
    assert!(!dir.join("ccting-search-delta.db").exists());
    assert!(writer.remove_file("a.ts").is_err(), "the batch is over");
    writer.begin().unwrap();
    writer
        .replace_file("a.ts", &[node("n1", "kept", "a.ts")])
        .unwrap();
    writer.commit().unwrap();
    assert_eq!(docs_of(&writer.sidecar).len(), 1);
}

#[test]
fn zit_aborting_with_no_batch_does_nothing() {
    let dir = TempDir::new("writer-abort-none");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.abort_batch();
    writer.begin().unwrap();
    writer.commit().unwrap();
}
