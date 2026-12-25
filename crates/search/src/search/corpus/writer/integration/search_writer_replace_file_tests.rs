// codechi:test zit
use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::kit_document_count;
use crate::search::corpus::corpus_test_support::kit_hits;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::corpus_test_support::node;

fn row(id: &str, file: &str, length: i64, tier: i64) -> (String, String, i64, i64) {
    (id.to_string(), file.to_string(), length, tier)
}

#[test]
fn zit_replace_retires_the_files_old_nodes_and_posts_the_new_ones_in_the_delta() {
    let dir = TempDir::new("writer-replace");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer
        .rebuild(&[node("n1", "old", "a.ts"), node("n2", "other", "b.ts")])
        .unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("a.ts", &[node("n3", "new", "a.ts")])
        .unwrap();
    writer.commit().unwrap();
    assert_eq!(
        docs_of(&writer.sidecar),
        [
            row("n1", "a.ts", 5, 2),
            row("n2", "b.ts", 5, 0),
            row("n3", "a.ts", 5, 1)
        ]
    );
    let meta = meta_of(&writer.sidecar).unwrap();
    assert_eq!(
        (meta.documents, meta.total_tokens, meta.delta_generation),
        (2, 10, 2)
    );
    assert_eq!(
        kit_hits(&dir.join("ccting-search-delta.db"), "new"),
        ["n3"]
    );
    assert_eq!(kit_document_count(&dir.join("ccting-search-delta.db")), 1);
}

#[test]
fn zit_replacing_twice_removes_the_first_delta_posting_and_a_moved_node_leaves_its_old_file() {
    let dir = TempDir::new("writer-replace-twice");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.rebuild(&[node("n1", "moving", "a.ts")]).unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("b.ts", &[node("n2", "first", "b.ts")])
        .unwrap();
    writer
        .replace_file("b.ts", &[node("n1", "moved", "b.ts")])
        .unwrap();
    writer.commit().unwrap();
    assert!(kit_hits(&dir.join("ccting-search-delta.db"), "first").is_empty());
    assert_eq!(kit_document_count(&dir.join("ccting-search-delta.db")), 1);
    assert_eq!(
        docs_of(&writer.sidecar),
        [row("n1", "b.ts", 5, 1), row("n2", "b.ts", 5, 2)]
    );
    assert_eq!(meta_of(&writer.sidecar).unwrap().documents, 1);
}

#[test]
fn zit_outside_a_batch_replace_is_refused() {
    let dir = TempDir::new("writer-replace-no-batch");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    let err = writer
        .replace_file("a.ts", &[node("n1", "x", "a.ts")])
        .unwrap_err();
    assert!(err.contains("outside begin/commit"), "{err}");
}
