// codechi:test rit
use super::super::open_writer_handles::open_writer_handles;
use super::super::write_base_tables::write_base_tables;
use super::super::write_base_tables_tests::tokens;
use ::shared::test_support::TempDir;
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::doc_row::doc_row;
use crate::search::corpus::doc_tier::DocTier;
use crate::search::corpus::search_meta::SearchMeta;

#[test]
fn zit_the_tables_become_exactly_the_rebuilds_rows_and_totals() {
    let dir = TempDir::new("write-base-tables");
    let sidecar = dir.join("ccting-search.db");
    let handles = open_writer_handles(&sidecar).unwrap();
    let rows = handles.rows.as_ref();
    rows.insert("search_docs", doc_row("stale", "x.ts", 3, DocTier::Retired))
        .unwrap();
    let old = SearchMeta {
        delta_generation: 7,
        store_revision: Some(9),
        content_basis: true,
        ..SearchMeta::default()
    };
    let docs = [
        ("n1", "a.ts", tokens("get user")),
        ("n2", "b.ts", tokens("set user name")),
    ];

    let meta = write_base_tables(&*handles.storage, &docs, 4, old, &mut || {}).unwrap();

    let expected = SearchMeta {
        documents: 2,
        total_tokens: 5,
        base_generation: 4,
        delta_generation: 8,
        store_revision: None,
        content_basis: false,
    };
    assert_eq!(meta, expected);
    assert_eq!(meta_of(&sidecar), Some(expected));
    let ids: Vec<(String, i64)> = docs_of(&sidecar).into_iter().map(|d| (d.0, d.3)).collect();
    assert_eq!(ids, [("n1".to_string(), 0), ("n2".to_string(), 0)]);
}
