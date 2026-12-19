// codechi:test rit
use super::super::open_writer_handles::open_writer_handles;
use super::super::write_base_tables::write_base_tables;
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::corpus_test_support::tokens;
use crate::search::corpus::doc_row::doc_row;
use crate::search::corpus::doc_tier::DocTier;
use crate::search::corpus::search_meta::SearchMeta;
use crate::search::corpus::write_search_meta::write_search_meta;
use ::shared::test_support::TempDir;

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
    assert_eq!(
        docs_of(&sidecar),
        [
            ("n1".into(), "a.ts".into(), 2, 0),
            ("n2".into(), "b.ts".into(), 3, 0),
        ]
    );
    assert!(!dir.join("ccting-search.db.tables.shard").exists());
}

#[test]
fn zit_rebuild_failure_preserves_rows_and_meta() {
    let dir = TempDir::new("write-base-duplicate");
    let sidecar = dir.join("ccting-search.db");
    let handles = open_writer_handles(&sidecar).unwrap();
    let rows = handles.rows.as_ref();
    rows.insert("search_docs", doc_row("stale", "x.ts", 3, DocTier::Retired))
        .unwrap();
    let old = SearchMeta {
        documents: 1,
        total_tokens: 3,
        base_generation: 2,
        delta_generation: 7,
        store_revision: Some(9),
        content_basis: true,
    };
    write_search_meta(rows, &old).unwrap();
    let docs = [
        ("duplicate", "a.ts", tokens("get user")),
        ("duplicate", "b.ts", tokens("set user name")),
    ];
    let error = write_base_tables(&*handles.storage, &docs, 4, old, &mut || {}).unwrap_err();
    assert!(error.starts_with("search sidecar: rebuild: "), "{error}");
    assert_eq!(docs_of(&sidecar), [("stale".into(), "x.ts".into(), 3, 2)]);
    assert_eq!(meta_of(&sidecar), Some(old));
    assert!(!dir.join("ccting-search.db.tables.shard").exists());
}
