use ::shared_model::UnresolvedReference;
use graph_data::StoreBatch;
use store_handle::Store;

use crate::rows::{call, file, node, reference};
use crate::temp_dir::TempDir;
/// `a.rs` (`caller`, calling `pct` in `b.rs` and in `c.rs`, and `util.greet`, unresolved), `b.rs` (`pct`, calling
/// `render`, unresolved), `c.rs` (another `pct`).
fn several_files(label: &str) -> (TempDir, Store) {
    let dir = TempDir::new(label);
    let store = Store::open_writer(&dir.index()).expect("open");
    let nodes = [node("a0", "caller", "a.rs", 1), node("b0", "pct", "b.rs", 1), node("c0", "pct", "c.rs", 1)];
    let edges = [call("a0", "b0", Some(4)), call("a0", "c0", Some(5))];
    let references = [reference("a0", "util.greet", "a.rs"), reference("b0", "render", "b.rs")];
    let files = [file("a.rs", "a"), file("b.rs", "b"), file("c.rs", "c")];
    store
        .write_batch(&StoreBatch { nodes: &nodes, edges: &edges, references: &references, files: &files })
        .expect("write");
    (dir, store)
}

#[test]
fn stale_resolution_edges_go_back_to_pending_references() {
    let (_dir, store) = several_files("sync-writes-rebind");
    let found = store.resolution_edges_by_target_name(&["pct"], 500, None).expect("read");
    let targets: Vec<&str> = found.iter().map(|e| e.edge.target.as_str()).collect();
    assert_eq!(targets, ["b0", "c0"]);
    assert!(found.iter().all(|e| e.source_file_path == "a.rs"));
    let back: Vec<UnresolvedReference> =
        found.iter().map(|e| reference(&e.edge.source, "pct", &e.source_file_path)).collect();
    let ids: Vec<i64> = found.iter().map(|e| e.edge_id).collect();
    assert_eq!(store.replace_edges_with_references(&ids, &back).expect("replace"), 2);
    let counts = store.counts().expect("counts");
    assert_eq!((counts.edges, counts.pending_references), (0, 4));
}

#[test]
fn parked_references_are_reopened_all_or_by_tail_across_files() {
    let (_dir, store) = several_files("sync-writes-requeue");
    let pending = store.pending_references_after(0, 10, None).expect("read");
    assert_eq!(store.park_references(&pending).expect("park"), 2);
    assert_eq!(store.requeue_parked_references(Some(&["greet"])).expect("by tail"), 1);
    let names: Vec<String> =
        store.pending_references_after(0, 10, None).expect("read").into_iter().map(|r| r.reference_name).collect();
    assert_eq!(names, ["util.greet"]);
    assert_eq!(store.requeue_parked_references(None).expect("all"), 1);
    assert_eq!(store.counts().expect("counts").pending_references, 2);
}

#[test]
fn replacing_one_file_leaves_the_others_and_their_references() {
    let (_dir, store) = several_files("sync-writes-replace");
    let nodes = [node("b1", "pct", "b.rs", 2)];
    let files = [file("b.rs", "b2")];
    let report = store
        .replace_file_rows(&["b.rs"], &StoreBatch { nodes: &nodes, files: &files, ..StoreBatch::default() })
        .expect("replace");
    assert_eq!(report.deleted_nodes, 1);
    let counts = store.counts().expect("counts");
    // a0 -> b0 and b0's reference went; a0 -> c0 and a0's reference stay.
    assert_eq!((counts.nodes, counts.edges, counts.pending_references), (3, 1, 1));
}
