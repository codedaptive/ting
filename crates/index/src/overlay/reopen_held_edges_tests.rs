// codechi:test zut
use std::collections::{BTreeSet, HashMap};

use super::reopen_held_edges::reopen_held_edges;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};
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

fn call(target: &str) -> Edge {
    let mut metadata = serde_json::Map::new();
    metadata.insert("refName".into(), target.into());
    metadata.insert("refKind".into(), "calls".into());
    Edge {
        source: "h".into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: Some(metadata),
        line: Some(7),
        column: Some(3),
        provenance: None,
    }
}

#[test]
fn reopen_held_edges_reads_only_needed_paths_and_replaces_only_moved_calls() {
    let held = BTreeSet::from(["held.rs".into(), "reread.rs".into()]);
    let read_again = BTreeSet::from(["reread.rs".into()]);
    let targets = HashMap::from([
        ("in_moved", node("in_moved", "moved.rs")),
        ("in_still", node("in_still", "still.rs")),
    ]);
    let moved_key = EdgeKey {
        source: "h".into(),
        target: "in_moved".into(),
        kind: EdgeKind::Calls,
        line: Some(7),
        col: Some(3),
    };
    for (name, changed, source, paths, lookups, expected, writes) in [
        ("held change", "held.rs", Some("h"), vec![], 0, 0, vec![]),
        ("mixed targets", "moved.rs", Some("h"), vec!["held.rs"], 1, 9,
            vec![(vec![moved_key], vec![String::from("h")])]),
        ("no nodes", "moved.rs", None, vec!["held.rs"], 0, 0, vec![]),
        ("unchanged targets", "other.rs", Some("h"), vec!["held.rs"], 1, 0, vec![]),
    ] {
        let files = HashMap::from([("held.rs", source.map(|id| node(id, "held.rs")))]);
        let edges = HashMap::from([("h", vec![call("in_moved"), call("in_still")])]);
        let mut reads = Vec::new();
        let mut edge_reads = 0;
        let mut target_reads = 0;
        let mut replacements = Vec::new();
        let count = reopen_held_edges(
            &held,
            &read_again,
            &BTreeSet::from([changed.into()]),
            &mut |path| {
                reads.push(path.to_owned());
                Ok(files.get(path).into_iter().flatten().cloned().collect())
            },
            &mut |ids| {
                edge_reads += 1;
                Ok(ids.iter().flat_map(|id| &edges[id]).cloned().collect())
            },
            &mut |ids| {
                target_reads += 1;
                Ok(ids.iter().map(|id| targets[id].clone()).collect())
            },
            &mut |keys, references| {
                replacements.push((
                    keys.to_vec(),
                    references.iter().map(|r| r.from_node_id.clone()).collect::<Vec<_>>(),
                ));
                Ok(9)
            },
        )
        .unwrap();
        assert_eq!(reads, paths, "{name}");
        assert_eq!((edge_reads, target_reads), (lookups, lookups), "{name}");
        assert_eq!(replacements, writes, "{name}");
        assert_eq!(count, expected, "{name}");
    }
}
