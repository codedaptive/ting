// codechi:test rit
use std::collections::HashSet;

use super::plan_rebind::plan_rebind;
use ::shared::{Edge, EdgeKind, Language, ReferenceKind, UnresolvedReference};
use ::store::ResolutionEdge;

/// A `calls` edge `edge_id` from `source` in `file`, stamped with `ref_name` when given, at line 4 column 8.
fn edge(edge_id: i64, source: &str, file: &str, ref_name: Option<&str>) -> ResolutionEdge {
    let metadata = ref_name.map(|name| {
        let mut map = serde_json::Map::new();
        map.insert("refName".into(), name.into());
        map.insert("refKind".into(), "calls".into());
        map
    });
    ResolutionEdge {
        edge_id,
        edge: Edge {
            source: source.into(),
            target: "target-node".into(),
            kind: EdgeKind::Calls,
            metadata,
            line: Some(4),
            column: Some(8),
            provenance: None,
        },
        source_file_path: file.into(),
        source_language: Language::Rust,
    }
}

fn changed(paths: &[&str]) -> HashSet<String> {
    paths.iter().map(|path| path.to_string()).collect()
}

#[test]
fn an_edge_from_a_changed_file_is_skipped() {
    let (ids, references) = plan_rebind(vec![edge(7, "caller", "fresh.rs", Some("h.greet"))], &changed(&["fresh.rs"]));
    assert!(ids.is_empty() && references.is_empty());
}

#[test]
fn an_unstamped_edge_is_skipped() {
    let (ids, references) = plan_rebind(vec![edge(7, "caller", "other.rs", None)], &changed(&[]));
    assert!(ids.is_empty() && references.is_empty());
}

#[test]
fn a_stamped_edge_from_an_unchanged_file_becomes_its_reference() {
    let (ids, references) = plan_rebind(vec![edge(7, "caller", "other.rs", Some("h.greet"))], &changed(&["fresh.rs"]));
    assert_eq!(ids, [7]);
    assert_eq!(
        references,
        [UnresolvedReference {
            from_node_id: "caller".into(),
            reference_name: "h.greet".into(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 4,
            column: 8,
            file_path: Some("other.rs".into()),
            language: Some(Language::Rust),
            candidates: None,
            row_id: None,
            ..Default::default()
        }]
    );
}

#[test]
fn kept_edges_stay_in_candidate_order() {
    let candidates = vec![
        edge(30, "c", "c.rs", Some("third")),
        edge(10, "a", "fresh.rs", Some("skipped")),
        edge(20, "b", "b.rs", Some("second")),
        edge(5, "d", "d.rs", None),
        edge(1, "e", "e.rs", Some("last")),
    ];
    let (ids, references) = plan_rebind(candidates, &changed(&["fresh.rs"]));
    assert_eq!(ids, [30, 20, 1]);
    let names: Vec<&str> = references.iter().map(|r| r.reference_name.as_str()).collect();
    assert_eq!(names, ["third", "second", "last"]);
}
