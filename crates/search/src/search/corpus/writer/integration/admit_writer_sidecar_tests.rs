// codechi:test zit
use super::super::admit_writer_sidecar::admit_writer_sidecar;
use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::node;

#[test]
fn a_missing_sidecar_is_none_and_one_with_a_corpus_is_admitted() {
    let dir = TempDir::new("admit-writer-sidecar");
    let sidecar = dir.join("ccting-search.db");
    assert!(admit_writer_sidecar(&sidecar).unwrap().is_none());
    assert_eq!(std::fs::read_dir(&dir.path).unwrap().count(), 0, "nothing created");

    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.rebuild(&[node("n1", "alpha", "a.ts")]).unwrap();
    drop(writer);
    assert!(admit_writer_sidecar(&sidecar).unwrap().is_some());
}
