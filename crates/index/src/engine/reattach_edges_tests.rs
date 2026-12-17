// codechi:test rit
use super::engine_test_support::{call, node};
use super::incoming_edge::IncomingEdge;
use super::reattach_edges::reattach_edges;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

fn from_a(target: &str, ref_name: Option<&str>) -> IncomingEdge {
    IncomingEdge {
        edge: call("a1", target, ref_name),
        source_file: "a.rs".into(),
        source_language: Language::Rust,
    }
}

#[test]
fn a_replaced_target_keeps_its_edge_and_a_vanished_one_becomes_its_reference() {
    let prior = [node("old-keep", "b.rs", "keep", 1), node("old-gone", "b.rs", "gone", 3)];
    let next = [node("new-keep", "b.rs", "keep", 4)];
    let incoming = vec![
        from_a("old-keep", Some("keep")),
        from_a("old-gone", Some("gone")),
        from_a("old-gone", None),
    ];
    let (edges, references) = reattach_edges(incoming, &prior, &next);
    assert_eq!(edges, [call("a1", "new-keep", Some("keep"))]);
    assert_eq!(references.len(), 1, "the unstamped edge is dropped");
    let r = &references[0];
    assert_eq!((r.from_node_id.as_str(), r.reference_name.as_str()), ("a1", "gone"));
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls));
    assert_eq!((r.file_path.as_deref(), r.language), (Some("a.rs"), Some(Language::Rust)));
}

#[test]
fn nothing_incoming_is_nothing_to_do() {
    let (edges, references) = reattach_edges(Vec::new(), &[node("x", "b.rs", "x", 1)], &[]);
    assert!(edges.is_empty() && references.is_empty());
}
