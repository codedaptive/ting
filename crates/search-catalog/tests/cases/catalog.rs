use crate::fixture::catalog;
use graph_api::FileWrites;
use graph_data::StoreBatch;
use graph_memory::MemoryGraph;
use search_catalog::NodeCatalog;
use search_fixture::Vocabulary;
use search_rows::{node, of_kind};
use shared_model::NodeKind;
use std::sync::Arc;

#[test]
fn live_rows() {
    let rows = catalog(&[node("b", "FOO", "b"), node("a", "café", "a")]);
    assert!(rows.row_id("b").unwrap() < rows.row_id("a").unwrap());
    assert_eq!(rows.row_id("missing"), None);
    assert!(rows.has_lower_name("FoO"));
    assert!(!rows.has_lower_name("CAFÉ"));
    let ids = ["a", "b", "gone", "b"].map(String::from).to_vec();
    assert_eq!(rows.ordered_live_ids(ids), ["b", "a"]);
}

#[test]
fn context() {
    let nodes = [node("a", "foo", "a"), of_kind(NodeKind::Class, node("b", "Foo", "b"))];
    let rows = catalog(&nodes);
    let names = ["foo".into(), "FOO".into()];
    assert!(rows.context_candidates(&[], &[], 1).is_empty());
    assert!(rows.context_candidates(&names, &[], 0).is_empty());
    let hits = rows.context_candidates(&names, &[], 8);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].id, "a");
    assert_eq!(hits[0].score, 21.0);
    assert_eq!(rows.context_candidates(&names, &[NodeKind::Class], 1), hits[1..]);
    let common: Vec<_> = (0..10).map(|i| node(&i.to_string(), "foo", &i.to_string())).collect();
    let common = catalog(&common).context_candidates(&names[..1], &[], 8);
    assert_eq!(common.len(), 8);
    assert!(common.iter().all(|row| row.score == 1.0));
}

#[test]
fn refresh() {
    let base = Arc::new(MemoryGraph::default());
    let mut graph = MemoryGraph::default();
    graph.pin_base(base.clone());
    let vocab = Vocabulary::default();
    let mut rows = NodeCatalog::default();
    rows.refresh(&graph, &vocab).unwrap();
    assert_eq!(rows.row_id("a"), None);
    let nodes = [node("a", "foo", "a")];
    let batch = StoreBatch { nodes: &nodes, ..Default::default() };
    graph.write_batch(&batch).unwrap();
    rows.refresh(&graph, &vocab).unwrap();
    let row = rows.row_id("a").unwrap();
    rows.refresh(&graph, &vocab).unwrap();
    base.write_batch(&batch).unwrap();
    assert!(rows.refresh(&graph, &vocab).unwrap_err().contains("reading the revision"));
    assert_eq!(rows.row_id("a"), Some(row));
}
