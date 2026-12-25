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
        below: false,
    }
}

#[test]
fn a_replaced_target_keeps_its_edge_and_a_vanished_one_becomes_its_reference() {
    let prior = [node("old-keep", "b.rs", "keep", 1), node("old-gone", "b.rs", "gone", 3)];
    let next = [node("new-keep", "b.rs", "keep", 4)];
    let below = |edge: IncomingEdge| IncomingEdge { below: true, ..edge };
    let moved = call("a1", "new-keep", Some("keep"));
    for (message, incoming, moved_edges, resurrected) in [
        ("a paired target's edge is moved", from_a("old-keep", Some("keep")), vec![moved], vec![]),
        ("a paired target's below edge needs nothing", below(from_a("old-keep", Some("keep"))), vec![], vec![]),
        ("an unpaired target's edge is its reference", from_a("old-gone", Some("gone")), vec![], vec!["gone"]),
        ("so is an unpaired target's below edge", below(from_a("old-gone", Some("gone"))), vec![], vec!["gone"]),
        ("the unstamped edge is dropped", from_a("old-gone", None), vec![], vec![]),
    ] {
        let (edges, references) = reattach_edges(vec![incoming], &prior, &next);
        assert_eq!(edges, moved_edges, "{message}");
        let names: Vec<&str> = references.iter().map(|r| r.reference_name.as_str()).collect();
        assert_eq!(names, resurrected, "{message}");
        for r in &references {
            assert_eq!(r.from_node_id, "a1", "{message}");
            assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls), "{message}");
            assert_eq!((r.file_path.as_deref(), r.language), (Some("a.rs"), Some(Language::Rust)), "{message}");
        }
    }
}

#[test]
fn nothing_incoming_is_nothing_to_do() {
    let (edges, references) = reattach_edges(Vec::new(), &[node("x", "b.rs", "x", 1)], &[]);
    assert!(edges.is_empty() && references.is_empty());
}
