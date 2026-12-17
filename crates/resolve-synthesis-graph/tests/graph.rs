use graph_api::{FileWrites, ReferenceWrites};
use graph_data::{ReferenceKey, StoreBatch};
use graph_memory::MemoryGraph;
use shared_model::fixtures::node;
use resolve_synthesis_graph::{contract, enclosing_fn, is_manual_mock_path, make_line_at, StagedSynthesisGraph,
                              StoreSynthesisGraph, SynthesisGraph};
use shared_model::{Edge, EdgeKind, FileRecord, Language, NodeKind, UnresolvedReference};

#[test]
fn graph_and_stage_share_reads() {
    let db = MemoryGraph::default();
    let r = UnresolvedReference {
        from_node_id: "a".into(), reference_name: "Base".into(), reference_kind: EdgeKind::Extends.into(),
        ..Default::default()
    };
    let call = Edge {
        source: "a".into(), target: "b".into(), kind: EdgeKind::Calls, metadata: None, provenance: None,
        line: Some(1), column: None,
    };
    db.write_batch(&StoreBatch {
        nodes: &[node("a", NodeKind::Function, "run", "run", "a.rs", Language::Rust, 1)],
        edges: &[call.clone()],
        files: &[FileRecord {
            path: "a.rs".into(), language: Language::Rust, content_hash: "h".into(), size: 1,
            node_count: 1, modified_at: 0, indexed_at: 0, errors: None, generated: None,
        }],
        references: &[r.clone()],
    }).unwrap();
    db.park_references_by_key(&[ReferenceKey::from(&r)]).unwrap();
    let graph = StoreSynthesisGraph::new(&db);
    contract::synthesis_graph(&graph);
    let mut stage = StagedSynthesisGraph { inner: &graph, staged: vec![call.clone()] };
    contract::synthesis_graph(&stage);
    let mut derived = Edge { target: "c".into(), ..call };
    derived.metadata = Some([("synthesizedBy".into(), false.into())].into_iter().collect());
    db.write_batch(&StoreBatch { edges: &[derived.clone()], ..Default::default() }).unwrap();
    assert_eq!(graph.edges_out("a", &[]).len(), 2);
    assert!(stage.edges_in("c", &[]).is_empty());
    stage.staged.push(derived.clone());
    assert_eq!(stage.edges_in("c", &[]), [derived]);
    assert!(graph.errors.take().is_none());
}

#[test]
fn source_positions_and_mock_directories_have_exact_boundaries() {
    let a = node("a", NodeKind::Function, "run", "run", "a.rs", Language::Rust, 2);
    let mut b = a.clone();
    b.id = "b".into();
    let nodes = [a, b];
    assert!(enclosing_fn(&nodes, 1).is_none());
    assert_eq!(enclosing_fn(&nodes, 2).unwrap().id, "b");
    assert!(enclosing_fn(&nodes, 12).is_some());
    assert!(enclosing_fn(&nodes, 13).is_none());
    let line = make_line_at("α\nb\n", 7);
    assert_eq!([line(2), line(3), line(5), line(0)], [7, 8, 9, 7]);
    assert!(is_manual_mock_path(r"src\__MOCKS__\x.ts"));
    assert!(!is_manual_mock_path("src/__mocks__"));
    assert!(!is_manual_mock_path("__mocks__x/a.ts"));
}
