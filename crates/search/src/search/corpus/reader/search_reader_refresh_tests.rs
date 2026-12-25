// codechi:test rit
use super::search_reader::SearchReader;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::SearchWriter;

#[test]
fn a_commit_reloads_the_delta_and_keeps_the_base() {
    let dir = TempDir::new("reader-refresh");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.rebuild(&[node("n1", "x", "a.ts")]).unwrap();
    let mut reader = SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap();
    let base_vocabulary = reader
        .view
        .as_ref()
        .unwrap()
        .base
        .as_ref()
        .unwrap()
        .vocabulary
        .clone();
    writer.begin().unwrap();
    writer
        .replace_file("b.ts", &[node("n2", "y", "b.ts")])
        .unwrap();
    writer.commit().unwrap();
    reader.refresh().unwrap();
    let view = reader.view.as_ref().unwrap();
    assert_eq!(
        (view.meta.base_generation, view.meta.delta_generation),
        (1, 2)
    );
    assert_eq!(view.base.as_ref().unwrap().vocabulary, base_vocabulary);
    assert!(view
        .delta
        .as_ref()
        .unwrap()
        .vocabulary
        .contains(&"y".to_string()));
    assert!(view.delta_live.contains("n2"));
}

#[test]
fn a_discarded_sidecar_is_an_error_even_after_a_new_one_appears() {
    let dir = TempDir::new("reader-refresh-discard");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.rebuild(&[node("n1", "x", "a.ts")]).unwrap();
    let mut reader = SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap();
    writer.discard(&search_index_file_path(&db)).unwrap();
    assert!(reader.refresh().unwrap_err().contains("discarded"));
    writer.rebuild(&[node("n2", "y", "b.ts")]).unwrap();
    assert!(reader.refresh().unwrap_err().contains("discarded"));
    assert!(SearchReader::open(&search_index_file_path(&db)).unwrap().is_some());
}
