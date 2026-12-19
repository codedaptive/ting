// codechi:test zut
use std::collections::{BTreeSet, HashMap};

use super::held_edges_to_reopen::held_edges_to_reopen;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, Provenance, ReferenceKind};
use ::store::EdgeKey;

fn node(id: &str, file: &str) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: id.into(),
        qualified_name: id.into(),
        file_path: file.into(),
        language: Language::Rust,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn call(target: &str, ref_name: Option<&str>, provenance: Option<Provenance>) -> Edge {
    let metadata = ref_name.map(|name| {
        let mut map = serde_json::Map::new();
        map.insert("refName".into(), name.into());
        map.insert("refKind".into(), "calls".into());
        map
    });
    Edge {
        source: "h".into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata,
        line: Some(7),
        column: Some(3),
        provenance,
    }
}

#[test]
fn only_edges_into_base_changed_unheld_paths_are_reopened() {
    let held: BTreeSet<String> = ["held.rs", "mine.rs"].into_iter().map(String::from).collect();
    let base_changed: BTreeSet<String> =
        ["moved.rs", "mine.rs"].into_iter().map(String::from).collect();
    let targets = HashMap::from([
        ("in_moved".to_string(), "moved.rs".to_string()),
        ("in_still".to_string(), "still.rs".to_string()),
        ("in_mine".to_string(), "mine.rs".to_string()),
    ]);
    for (name, edge, reopened) in [
        ("target in a base-changed unheld path", call("in_moved", Some("f"), None), true),
        ("target gone from the merged view", call("vanished", Some("f"), None), true),
        ("target in an unchanged path", call("in_still", Some("f"), None), false),
        ("target in a held path", call("in_mine", Some("f"), None), false),
        ("no reference stamp", call("in_moved", None, None), false),
        ("synthesized", call("in_moved", Some("f"), Some(Provenance::Heuristic)), false),
    ] {
        let (keys, references) =
            held_edges_to_reopen(&[node("h", "held.rs")], vec![edge.clone()], &targets, &held, &base_changed);
        if reopened {
            assert_eq!(keys, [EdgeKey::from(&edge)], "{name}");
            assert_eq!(references.len(), 1, "{name}");
            let r = &references[0];
            assert_eq!((r.from_node_id.as_str(), r.reference_name.as_str()), ("h", "f"), "{name}");
            assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls), "{name}");
            assert_eq!((r.line, r.column), (7, 3), "{name}");
            assert_eq!((r.file_path.as_deref(), r.language), (Some("held.rs"), Some(Language::Rust)), "{name}");
        } else {
            assert!(keys.is_empty() && references.is_empty(), "{name}");
        }
    }
}
