//! Build the shared crate's sources and a chain of callers twice on several threads with a fixed
//! clock. The stored rows must agree, including resolved edges and parked references.

use std::path::Path;

use ::shared_model::EdgeKind;
use ::shared_model::ReferenceKind;
use ::store_handle::Store;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::index_types::ResolutionOutcome;

use crate::support::{temp_tree, write};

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

fn copy_sources(source: &Path, target: &Path) {
    std::fs::create_dir_all(target).unwrap();
    for file in std::fs::read_dir(source).unwrap() {
        let file = file.unwrap();
        let dest = target.join(file.file_name());
        if file.file_type().unwrap().is_dir() {
            copy_sources(&file.path(), &dest);
        } else if file.file_type().unwrap().is_file() {
            std::fs::copy(file.path(), dest).unwrap();
        }
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_the_same_tree_built_twice_gives_the_same_store", move || {
        let tree = temp_tree("index-determinism");
        let shared = tree.root.join("src");
        copy_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../shared/src"), &shared);
        // Keep the extraction window turning even when shared shrinks to a few re-exports.
        for i in 0..12 {
            let next = (i + 1) % 12;
            write(&shared, &format!("calls{i}.rs"), &format!("pub fn call{i}() {{ call{next}(); }}\n"));
        }
        let first = snapshot(&build(&shared, &tree.root.join("first.db")));
        let second = snapshot(&build(&shared, &tree.root.join("second.db")));
        assert!(first.len() > 100, "{} rows", first.len());
        assert_eq!(first.len(), second.len());
        for (a, b) in first.iter().zip(&second) {
            assert_eq!(a, b);
        }
    });
}
