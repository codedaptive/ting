// codechi:test rit
use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::DATABASE_FILENAME;
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::kit_document_count;
use crate::search::corpus::corpus_test_support::kit_hits;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::search_meta::SearchMeta;

#[test]
fn rit_a_rebuild_writes_a_base_the_tables_and_the_totals() {
    let dir = TempDir::new("writer-rebuild");
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    let nodes = [node("n1", "getUser", "a.ts"), node("n2", "setUser", "b.ts")];
    writer.rebuild(&nodes).unwrap();
    let sidecar = writer.sidecar.clone();
    // Each node: id `n1` (1), name (1), qualified name `a.ts::getUser` (3).
    assert_eq!(
        docs_of(&sidecar),
        [
            ("n1".to_string(), "a.ts".to_string(), 5, 0),
            ("n2".to_string(), "b.ts".to_string(), 5, 0)
        ]
    );
    assert_eq!(
        meta_of(&sidecar),
        Some(SearchMeta {
            documents: 2,
            total_tokens: 10,
            base_generation: 1,
            delta_generation: 1,
            store_revision: None,
            content_basis: false,
        })
    );
    let base = dir.join("ccting-search-base-1.db");
    assert_eq!(kit_hits(&base, "ts"), ["n1", "n2"]);
    // The base holds the nodes and nothing else: no padding documents.
    assert_eq!(kit_document_count(&base), 2);
}

#[test]
fn rit_a_second_rebuild_moves_to_a_new_base_and_clears_the_delta() {
    let dir = TempDir::new("writer-rebuild-again");
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    writer.rebuild(&[node("n1", "old", "a.ts")]).unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("b.ts", &[node("n2", "synced", "b.ts")])
        .unwrap();
    writer.commit().unwrap();
    assert_eq!(
        kit_hits(&dir.join("ccting-search-delta.db"), "synced"),
        ["n2"]
    );

    writer
        .rebuild(&[node("n3", "fresh", "c.ts"), node("n3", "fresher", "c.ts")])
        .unwrap();
    assert!(!dir.join("ccting-search-base-1.db").exists());
    assert_eq!(
        kit_hits(&dir.join("ccting-search-base-2.db"), "fresher"),
        ["n3"]
    );
    assert!(kit_hits(&dir.join("ccting-search-base-2.db"), "fresh").is_empty());
    assert!(kit_hits(&dir.join("ccting-search-delta.db"), "synced").is_empty());
    assert_eq!(kit_document_count(&dir.join("ccting-search-delta.db")), 0);
    assert_eq!(kit_document_count(&dir.join("ccting-search-base-2.db")), 1);
    assert_eq!(docs_of(&writer.sidecar).len(), 1);
    let meta = meta_of(&writer.sidecar).unwrap();
    assert_eq!(
        (meta.documents, meta.base_generation, meta.delta_generation),
        (1, 2, 3)
    );
}

#[test]
fn rit_a_rebuild_drops_a_batch_left_open() {
    let dir = TempDir::new("writer-rebuild-open-batch");
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("b.ts", &[node("n2", "abandoned", "b.ts")])
        .unwrap();
    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    assert_eq!(docs_of(&writer.sidecar).len(), 1);
    assert!(!dir.join("ccting-search-delta.db").exists());
}
