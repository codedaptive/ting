use crate::expand_context_tests::n;
use graph_reader::contracts::rows::edge;
use graph_traversal::Subgraph;
use shared_model::{EdgeKind, NodeKind, Provenance};
use tool_explore_context::*;
#[test]
fn only_paths_connecting_two_query_roots_render_and_dynamic_hops_are_marked() {
    let mut sub = Subgraph::default();
    for id in ["a", "b", "c"] {
        sub.insert(n(id, NodeKind::Function));
    }
    sub.roots = vec!["a".into()];
    sub.edges = vec![edge("a", "b", EdgeKind::Calls, None), edge("b", "c", EdgeKind::Calls, None)];
    assert!(build_call_paths_section(&sub).is_empty());
    sub.roots.push("c".into());
    sub.edges[1].provenance = Some(Provenance::Heuristic);
    sub.edges[1].metadata =
        serde_json::json!({"synthesizedBy":"interface-impl","registeredAt":"src/wire.rs:9"}).as_object().cloned();
    let text = build_call_paths_section(&sub);
    assert!(text.contains("a → b →[interface → impl @src/wire.rs:9] c"));
    assert!(text.contains("dynamic dispatch bridged by Ting"));
}
