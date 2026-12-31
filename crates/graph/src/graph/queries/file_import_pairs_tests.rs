// codechi:test rit
//! Distinct cross-file import pairs.

use super::file_import_pairs::file_import_pairs;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::{edge, file, node};
use ::shared::{Edge, EdgeKind, Language, NodeKind};

fn graph(edges: Vec<Edge>) -> InMemoryGraph {
    let ts = Language::Typescript;
    let f = |id: &str, path: &str| node(id, NodeKind::Function, id, id, path, ts, 1);
    InMemoryGraph::new(
        vec![
            f("a", "a.ts"),
            f("a2", "a.ts"),
            f("b", "b.ts"),
            f("b2", "b.ts"),
        ],
        edges,
        vec![file("a.ts", ts), file("b.ts", ts)],
    )
}

#[test]
fn zut_calls_between_files_are_not_import_pairs() {
    assert_eq!(
        file_import_pairs(&graph(vec![edge("a", "b", EdgeKind::Calls, None)])),
        Vec::<(String, String)>::new()
    );
}

#[test]
fn zut_imports_within_one_file_are_excluded() {
    assert_eq!(
        file_import_pairs(&graph(vec![edge("a", "a2", EdgeKind::Imports, None)])),
        Vec::<(String, String)>::new()
    );
}

#[test]
fn zut_imports_to_unstored_nodes_are_excluded() {
    assert_eq!(
        file_import_pairs(&graph(vec![edge("a", "missing", EdgeKind::Imports, None)])),
        Vec::<(String, String)>::new()
    );
}

#[test]
fn zut_multiple_imports_between_files_produce_one_pair() {
    let mut pairs = file_import_pairs(&graph(vec![
        edge("a", "b", EdgeKind::Imports, None),
        edge("a2", "b2", EdgeKind::Imports, None),
    ]));
    pairs.sort();
    assert_eq!(pairs, vec![("a.ts".into(), "b.ts".into())]);
}

#[test]
fn zut_imports_in_both_directions_produce_two_pairs() {
    let mut pairs = file_import_pairs(&graph(vec![
        edge("a", "b", EdgeKind::Imports, None),
        edge("b", "a", EdgeKind::Imports, None),
    ]));
    pairs.sort();
    assert_eq!(
        pairs,
        vec![
            ("a.ts".into(), "b.ts".into()),
            ("b.ts".into(), "a.ts".into())
        ]
    );
}
