// codechi:test rit
use super::super::batch_op::BatchOp;
use super::super::open_delta_handles::open_delta_handles;
use super::super::open_writer_handles::open_writer_handles;
use super::super::replay_batch::replay_batch;
use super::super::run_in_transaction::run_in_transaction;
use ::shared::test_support::TempDir;
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::kit_hits;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::search_meta::SearchMeta;

fn row(id: &str, file: &str, length: i64, tier: i64) -> (String, String, i64, i64) {
    (id.to_string(), file.to_string(), length, tier)
}

#[test]
fn zit_ops_replay_in_call_order() {
    let dir = TempDir::new("replay-batch-order");
    let sidecar = dir.join("ccting-search.db");
    let handles = open_writer_handles(&sidecar).unwrap();
    let delta = open_delta_handles(&sidecar).unwrap();
    let ops = [
        BatchOp::Replace {
            path: "a.ts".into(),
            nodes: vec![node("n1", "new", "a.ts")],
        },
        BatchOp::Replace {
            path: "b.ts".into(),
            nodes: vec![node("n1", "moved", "b.ts")],
        },
        BatchOp::Remove {
            path: "a.ts".into(),
        },
    ];
    let mut meta = SearchMeta::default();

    run_in_transaction(delta.storage.as_ref(), &mut |delta_rows| {
        replay_batch(handles.rows.as_ref(), &delta.store, delta_rows, &mut meta, &ops)
    })
    .unwrap();

    // In call order n1 ends in b.ts and the later remove of a.ts finds nothing live there.
    assert_eq!(docs_of(&sidecar), [row("n1", "b.ts", 5, 1)]);
    assert_eq!((meta.documents, meta.total_tokens), (1, 5));
    let delta = dir.join("ccting-search-delta.db");
    assert!(kit_hits(&delta, "new").is_empty());
    assert_eq!(kit_hits(&delta, "moved"), ["n1"]);
}

#[test]
fn zit_a_replace_posts_and_counts_every_node() {
    let dir = TempDir::new("replay-batch-count");
    let sidecar = dir.join("ccting-search.db");
    let handles = open_writer_handles(&sidecar).unwrap();
    let delta = open_delta_handles(&sidecar).unwrap();
    let ops = [BatchOp::Replace {
        path: "a.ts".into(),
        nodes: vec![node("n1", "old", "a.ts"), node("n3", "new", "a.ts")],
    }];
    let mut meta = SearchMeta {
        documents: 4,
        total_tokens: 20,
        ..SearchMeta::default()
    };

    run_in_transaction(delta.storage.as_ref(), &mut |delta_rows| {
        replay_batch(handles.rows.as_ref(), &delta.store, delta_rows, &mut meta, &ops)
    })
    .unwrap();

    assert_eq!(
        docs_of(&sidecar),
        [row("n1", "a.ts", 5, 1), row("n3", "a.ts", 5, 1)]
    );
    assert_eq!((meta.documents, meta.total_tokens), (6, 30));
}
