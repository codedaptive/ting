use ::shared_model::{EdgeKind, NodeKind, ReferenceKind, UnresolvedReference};
use tool_support_lookup::{failed_references, unlinked_names_note};
use graph_api::{FileWrites, ReferenceWrites};
use graph_data::{GraphError, ReferenceKey, StoreBatch};
use graph_memory::MemoryGraph;

#[test]
fn failed_references_use_the_callers_path_and_sort_each_site_once() {
    let nodes = [
        shared_model::fixtures::node("first", NodeKind::Function, "target", "target", "src/a.rs", shared_model::Language::Rust, 1),
        shared_model::fixtures::node("other", NodeKind::Function, "other", "other", "src/b.rs", shared_model::Language::Rust, 1),
        shared_model::fixtures::node("second", NodeKind::Function, "target", "target", "src/c.rs", shared_model::Language::Rust, 1),
    ];
    let graph = MemoryGraph::default();
    assert!(unlinked_names_note(failed_references(&graph), &nodes).unwrap().is_empty());
    let references =
        [(24, Some("src/lib.rs")), (10, None), (2, Some(""))].map(|(line, path)| UnresolvedReference {
            from_node_id: "first".into(),
            reference_name: "target".into(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line,
            column: 1,
            file_path: path.map(str::to_owned),
            language: None,
            candidates: None,
            row_id: None,
        });
    graph.write_batch(&StoreBatch { nodes: &nodes, references: &references, ..Default::default() }).unwrap();
    let keys = references.iter().map(ReferenceKey::from).collect::<Vec<_>>();
    assert_eq!(graph.park_references_by_key(&keys).unwrap(), 3);
    let sites = tool_support_lookup::unlinked_reference_sites(failed_references(&graph), &["target"]).unwrap();
    assert_eq!(sites, [("src/a.rs".into(), 2), ("src/a.rs".into(), 10), ("src/lib.rs".into(), 24)]);
    let note = unlinked_names_note(failed_references(&graph), &nodes).unwrap();
    assert!(note.contains("target, other") && !note.contains("other, target"), "{note}");
}

#[test]
fn unlinked_names_note_returns_store_read_error() {
    let nodes = [shared_model::fixtures::node("target", NodeKind::Function, "target", "target", "src/target.rs", shared_model::Language::Rust, 1)];
    let result = unlinked_names_note(|names| {
        assert_eq!(names, ["target"]);
        Err(GraphError::ReadOnly)
    }, &nodes);
    assert_eq!(result, Err(GraphError::ReadOnly));
}
