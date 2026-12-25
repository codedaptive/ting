// codechi:test rit
use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::kit_document_count;
use crate::search::corpus::corpus_test_support::kit_hits;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::SearchReader;

#[test]
fn a_commit_without_a_rebuild_starts_a_corpus_with_no_base() {
    let dir = TempDir::new("writer-commit-first");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("a.ts", &[node("n1", "x", "a.ts")])
        .unwrap();
    writer.commit().unwrap();
    let meta = meta_of(&writer.sidecar).unwrap();
    assert_eq!(
        (meta.documents, meta.base_generation, meta.delta_generation),
        (1, 0, 1)
    );
    assert_eq!(kit_document_count(&dir.join("ccting-search-delta.db")), 1);
}

#[test]
fn the_delta_holds_exactly_the_posted_nodes_and_a_term_in_all_of_them_is_found() {
    let dir = TempDir::new("writer-commit-no-pads");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    let nodes: Vec<_> = (0..300)
        .map(|i| node(&format!("n{i}"), "common", "a.ts"))
        .collect();
    writer.begin().unwrap();
    writer.replace_file("a.ts", &nodes).unwrap();
    writer.commit().unwrap();
    let delta = dir.join("ccting-search-delta.db");
    assert_eq!(kit_document_count(&delta), 300);
    assert_eq!(kit_hits(&delta, "common").len(), 300);
    let found = SearchReader::open(&search_index_file_path(&db))
        .unwrap()
        .unwrap()
        .phrase_matches(&["common".to_string()], false)
        .unwrap();
    assert_eq!((found.ids.len(), found.base, found.delta), (300, 0, 300));
}

#[test]
fn a_commit_without_begin_is_refused() {
    let dir = TempDir::new("writer-commit-no-begin");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    assert!(writer.commit().unwrap_err().contains("without begin"));
}

#[test]
fn a_second_begin_drops_the_abandoned_batch() {
    let dir = TempDir::new("writer-begin-again");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("a.ts", &[node("n1", "abandoned", "a.ts")])
        .unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("b.ts", &[node("n2", "kept", "b.ts")])
        .unwrap();
    writer.commit().unwrap();
    let ids: Vec<String> = docs_of(&writer.sidecar).into_iter().map(|d| d.0).collect();
    assert_eq!(ids, ["n2"]);
    assert!(kit_hits(&dir.join("ccting-search-delta.db"), "abandoned").is_empty());
}
