// codechi:test zit
use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::corpus_test_support::node;

#[test]
fn zit_removing_a_file_retires_its_nodes_and_their_tokens() {
    let dir = TempDir::new("writer-remove");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer
        .rebuild(&[node("n1", "a", "a.ts"), node("n2", "b", "b.ts")])
        .unwrap();
    writer.begin().unwrap();
    writer.remove_file("a.ts").unwrap();
    writer.remove_file("never-indexed.ts").unwrap();
    writer.commit().unwrap();
    let tiers: Vec<i64> = docs_of(&writer.sidecar).iter().map(|d| d.3).collect();
    assert_eq!(tiers, [2, 0]);
    let meta = meta_of(&writer.sidecar).unwrap();
    assert_eq!((meta.documents, meta.total_tokens), (1, 5));
}

#[test]
fn zit_outside_a_batch_remove_is_refused() {
    let dir = TempDir::new("writer-remove-no-batch");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    assert!(writer.remove_file("a.ts").is_err());
}
