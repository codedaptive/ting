//! A cold build with parallel resolution enabled stores the same graph as the sequential driver.

use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::shared_model::{EdgeKind, ReferenceKind, UnresolvedReference};
use ::store_handle::Store;

use crate::parallel_resolution_support::{build, fixture, options, CALLS_PER_FILE};
use crate::support::temp_tree;

// Two full batches above the store adapter's 1,000-reference fan-out boundary.
const FILES: usize = 12;
const CALLS: usize = FILES * CALLS_PER_FILE;

fn snapshot(store: &Store) -> Vec<String> {
    let mut kinds: Vec<ReferenceKind> = EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind)).collect();
    kinds.push(ReferenceKind::FunctionRef);
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!("{file:?}"));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
        rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|edge| format!("{edge:?}")));
        for node in nodes {
            rows.extend(store.references_from(&node.id, &kinds).unwrap().into_iter().map(|reference| {
                format!("{:?}", UnresolvedReference { row_id: None, ..reference })
            }));
            rows.push(format!("{node:?}"));
        }
    }
    rows.extend(store.pending_references_after(0, 1_000_000, None).unwrap().into_iter().map(|reference| {
        format!("pending {:?}", UnresolvedReference { row_id: None, ..reference })
    }));
    rows.sort();
    rows
}

#[test]
fn rit_parallel_cold_resolution_matches_the_sequential_graph_and_progress() {
    let tree = temp_tree("index-parallel-resolution");
    let root = tree.root.join("repo");
    fixture(&root, FILES);
    let (sequential, seq_stored, seq_total, seq_edges, _) = build(&root, &tree.root.join("sequential.db"), false);
    let (parallel, stored, total, edges, reports) = build(&root, &tree.root.join("parallel.db"), true);

    // This checks the cold-build wiring, including its initial zero. The pool is
    // exercised separately with the same sources and a configurable start gate.
    assert!(stored >= CALLS);
    assert!(total >= CALLS && edges > 0, "tried {total}, wrote {edges}");
    assert_eq!(parallel.counts().unwrap().pending_references, 0);
    assert!(reports.windows(2).all(|w| w[1] - w[0] <= 100), "{reports:?}");
    assert!(seq_edges > 0, "fixture must resolve cross-file calls");
    let caller = sequential.nodes_by_name("caller0").unwrap();
    let target = sequential.nodes_by_name("target1").unwrap();
    assert_eq!(caller.len(), 1);
    assert_eq!(target.len(), 1);
    assert!(sequential
        .edges_out(&caller[0].id, &[EdgeKind::Calls])
        .unwrap()
        .iter()
        .any(|edge| edge.target == target[0].id));
    assert_eq!(stored, seq_stored);
    assert_eq!(edges, seq_edges);
    assert_eq!(parallel.counts().unwrap(), sequential.counts().unwrap());
    assert_eq!(snapshot(&parallel), snapshot(&sequential));
    assert_eq!(reports.first(), Some(&0), "{reports:?}");
    assert!(reports.windows(2).all(|w| w[0] < w[1]), "{reports:?}");
    assert_eq!(total, seq_total);
    assert_eq!(reports.last(), Some(&seq_total), "{reports:?}");
}

#[test]
fn pooled_batches_match_sequential_writes_and_report_every_hundred_references() {
    use resolve_store_driver::ParallelResolve;
    use resolve_store_parallel::resolve_store_references_parallel;

    let tree = temp_tree("pooled-resolution");
    let root = tree.root.join("repo");
    fixture(&root, FILES);
    let resolve = |name: &str, workers| {
        let store = Store::open_writer(&tree.root.join(name)).unwrap();
        let settings = IndexOptions { resolve: false, ..options(false) };
        let result = index_repo(&root, &store, &settings, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        let calls = store.pending_references_after(0, CALLS, Some(false)).unwrap().len();
        assert!(calls >= CALLS, "not enough calls for two pooled batches: {calls}");
        let mut progress = Vec::new();
        let pool = ParallelResolve { workers, min_refs: calls, ..ParallelResolve::default() };
        let run = resolve_store_references_parallel(&store, &root, pool, CALLS / 2, &mut |n| progress.push(n)).unwrap();
        assert!(run.stats.total >= calls && run.edges > 0);
        assert_eq!(run.counts.pending_references, 0);
        assert!(progress.first().is_some_and(|&n| (1..=100).contains(&n)));
        assert!(progress.windows(2).all(|w| w[0] < w[1] && w[1] - w[0] <= 100), "{progress:?}");
        assert_eq!(progress.last(), Some(&run.stats.total));
        (snapshot(&store), run.counts, run.stats.total, run.edges)
    };
    assert_eq!(resolve("parallel.db", 4), resolve("sequential.db", 1));
}
