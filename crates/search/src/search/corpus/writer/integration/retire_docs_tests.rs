// codechi:test rit
use super::super::open_delta_handles::open_delta_handles;
use super::super::open_writer_handles::open_writer_handles;
use super::super::retire_docs::retire_docs;
use super::super::run_in_transaction::run_in_transaction;
use ::shared::test_support::TempDir;
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::kit_hits;
use crate::search::corpus::doc_row::doc_row;
use crate::search::corpus::doc_tier::DocTier;
use crate::search::corpus::search_meta::SearchMeta;

fn row(id: &str, file: &str, length: i64, tier: i64) -> (String, String, i64, i64) {
    (id.to_string(), file.to_string(), length, tier)
}

#[test]
fn zit_live_rows_of_the_file_or_the_ids_are_retired_and_leave_the_totals() {
    let dir = TempDir::new("retire-docs");
    let sidecar = dir.join("ccting-search.db");
    let handles = open_writer_handles(&sidecar).unwrap();
    let delta = open_delta_handles(&sidecar).unwrap();
    let rows = &handles.rows;
    for (id, file, tier) in [
        ("base", "a.ts", DocTier::Base),
        ("delta", "a.ts", DocTier::Delta),
        ("moved", "b.ts", DocTier::Base),
        ("other", "b.ts", DocTier::Base),
        ("gone", "a.ts", DocTier::Retired),
    ] {
        rows.insert("search_docs", doc_row(id, file, 4, tier))
            .unwrap();
    }
    delta
        .store
        .index("delta", &["word".to_string()])
        .unwrap();
    let mut meta = SearchMeta {
        documents: 4,
        total_tokens: 16,
        ..SearchMeta::default()
    };

    run_in_transaction(delta.storage.as_ref(), &mut |delta_rows| {
        retire_docs(handles.rows.as_ref(), &delta.store, delta_rows, &mut meta, "a.ts", &["moved", "unknown"])
    })
    .unwrap();

    assert_eq!((meta.documents, meta.total_tokens), (1, 4));
    assert_eq!(
        docs_of(&sidecar),
        [
            row("base", "a.ts", 4, 2),
            row("delta", "a.ts", 4, 2),
            row("gone", "a.ts", 4, 2),
            row("moved", "b.ts", 4, 2),
            row("other", "b.ts", 4, 0),
        ]
    );
    assert!(kit_hits(&dir.join("ccting-search-delta.db"), "word").is_empty());
}

#[test]
fn zit_nothing_live_retires_nothing() {
    let dir = TempDir::new("retire-docs-none");
    let sidecar = dir.join("ccting-search.db");
    let handles = open_writer_handles(&sidecar).unwrap();
    let delta = open_delta_handles(&sidecar).unwrap();
    let mut meta = SearchMeta::default();
    run_in_transaction(delta.storage.as_ref(), &mut |delta_rows| {
        retire_docs(handles.rows.as_ref(), &delta.store, delta_rows, &mut meta, "a.ts", &[])
    })
    .unwrap();
    assert_eq!(meta, SearchMeta::default());
}
