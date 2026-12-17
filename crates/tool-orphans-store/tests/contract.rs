mod cases;
use cases::fake_reads_tests;

use fake_reads_tests::{edge, node, reference, Reads};
use shared_model::EdgeKind;
use tool_orphans_store::orphans_store_over;
use tool_orphans_model::OrphansStore;
use reference_data::reference_name_tail;

#[test]
fn graph_adapter_meets_the_orphan_contract() {
    let mut reads = Reads {
        nodes: vec![
            node("m", "run", "method", "a.rs"),
            node("t", "Widget", "class", "a.rs"),
            node("caller", "invoke", "function", "b.rs"),
            node("base", "Base", "class", "b.rs"),
        ],
        edges: vec![
            edge("t", "m", EdgeKind::Contains), edge("caller", "m", EdgeKind::Calls),
            edge("t", "base", EdgeKind::Implements), edge("t", "m", EdgeKind::Exports),
        ],
        failed: vec![reference("t", "pkg::Other", EdgeKind::Extends, Some("a.rs"))],
        ..Default::default()
    };
    reads.nodes.extend(tool_orphans_model::contracts::OVERLAPS.map(|(id, kind, start, end)| {
        let mut n = node(id, id, kind, "a.rs");
        n.start_line = start;
        n.end_line = end;
        n
    }));
    let graph = reads.graph();
    let file = shared_model::FileRecord {
        path: "a.rs".into(), content_hash: "abc".into(), language: shared_model::Language::Rust,
        size: 10, modified_at: 1, indexed_at: 1, node_count: 10, errors: None, generated: Some(false),
    };
    graph_api::FileWrites::write_batch(&graph, &graph_data::StoreBatch { files: &[file], ..Default::default() }).unwrap();
    tool_orphans_model::contracts::store(&orphans_store_over(&graph, reference_name_tail));
}

#[test]
fn mixed_reference_tails_share_one_lookup() {
    let graph = Reads {
        nodes: vec![node("src", "Caller", "function", "a.rs")],
        failed: vec![
            reference("src", "package:app/widget.dart", EdgeKind::Imports, None),
            reference("src", "pkg::run/2", EdgeKind::Calls, None),
            reference("src", "lazy-import:./pages/Team", EdgeKind::References, None),
        ],
        ..Default::default()
    }.graph();
    let store = orphans_store_over(&graph, reference_name_tail);
    let names = ["widget", "run", "module:Team", "widget"].map(String::from);
    let mut tails: Vec<_> = store.failed_refs_named(&names).unwrap().into_iter().map(|r| r.name_tail).collect();
    tails.sort();
    assert_eq!(tails, ["module:Team", "run", "widget"]);
}
