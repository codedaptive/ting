// codechi:test rit
//! Two cold builds of the same tree give the same store: this repository's own `crates/shared/src`, built and resolved twice
//! on several threads with one fixed clock, read back row by row.

use std::path::Path;

use ::shared::EdgeKind;
use ::shared::ReferenceKind;
use ::store::Store;
use ::index::index_repo;
use ::index::IndexOptions;
use ::index::NoSearchSink;
use ::index::ResolutionOutcome;

use crate::support::temp_tree;

/// Everything a build stores, in a fixed order: file records, then per file its nodes and the edges out of them
/// (sorted, so the insertion order the store breaks ties by, `edges.id`, does not count) and the reference rows
/// left on its nodes, then the pending references in row order (none, after a resolution that completed).
fn snapshot(store: &Store) -> Vec<String> {
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!("{file:?}"));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        let mut edges: Vec<String> = store
            .edges_out_of(&ids, &[])
            .unwrap()
            .iter()
            .map(|e| format!("{e:?}"))
            .collect();
        edges.sort();
        rows.extend(nodes.iter().map(|n| format!("{n:?}")));
        rows.extend(edges);
        for node in &nodes {
            let left = store.references_from(&node.id, &LEFT_KINDS).unwrap();
            rows.extend(left.iter().map(|r| format!("{r:?}")));
        }
    }
    let references = store.pending_references_after(0, 1_000_000, None).unwrap();
    rows.extend(references.iter().map(|r| format!("{r:?}")));
    rows
}

/// The reference kinds whose rows left after resolution (the parked failures) are compared too.
const LEFT_KINDS: [ReferenceKind; 5] = [
    ReferenceKind::Edge(EdgeKind::Calls),
    ReferenceKind::Edge(EdgeKind::References),
    ReferenceKind::Edge(EdgeKind::Imports),
    ReferenceKind::Edge(EdgeKind::Extends),
    ReferenceKind::Edge(EdgeKind::Implements),
];

fn build(root: &Path, db: &Path) -> Store {
    let store = Store::open_writer(db).unwrap();
    let options = IndexOptions {
        threads: 4,
        window: 3,
        indexed_at: Some(1_700_000_000_000),
        ..IndexOptions::default()
    };
    let result = index_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success && result.files_indexed > 10, "{result:?}");
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not run: {:?}", result.resolution)
    };
    assert!(run.edges > 0, "the resolved edges are part of what is compared: {run:?}");
    store
}

#[test]
fn rit_the_same_tree_built_twice_gives_the_same_store() {
    let tree = temp_tree("index-determinism");
    let shared = Path::new(env!("CARGO_MANIFEST_DIR")).join("../shared/src");
    let first = snapshot(&build(&shared, &tree.root.join("first.db")));
    let second = snapshot(&build(&shared, &tree.root.join("second.db")));
    assert!(first.len() > 100, "{} rows", first.len());
    assert_eq!(first.len(), second.len());
    for (a, b) in first.iter().zip(&second) {
        assert_eq!(a, b);
    }
}
