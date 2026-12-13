use crate::compare::compare_reads;
use crate::fixtures::*;
use shared::test_support::TempDir as TestDir;
use shared::{EdgeKind, Language, ReferenceKind};
use store_handle::Store;
use store_overlay::LayeredStore;
use store_graph_adapter::native::*;
use store_types::{EdgeKey, ReferenceKey, StoreBatch};
struct Pair {
    _dir: TestDir,
    full: Store,
    layer: LayeredStore,
}

fn pair(label: &str) -> Pair {
    let (dir, base) = writer(label);
    let full = Store::open_writer(&dir.join("full.db")).unwrap();
    base.fill_search_counts().unwrap();
    full.fill_search_counts().unwrap();
    let nodes = [
        node("a", "alpha", "a.ts", 1),
        node("b", "beta", "b.ts", 1),
        node("c", "gamma", "c.ts", 1),
        node("d", "delta", "d.ts", 1),
    ];
    let edges = [
        edge("b", "a", EdgeKind::Calls, Some(1)),
        edge("c", "a", EdgeKind::Calls, Some(2)),
        edge("d", "a", EdgeKind::Calls, Some(3)),
        edge("a", "b", EdgeKind::References, Some(4)),
    ];
    let refs = [reference("b", "missing.alpha", "b.ts"), reference("c", "missing.beta", "c.ts")];
    let files = [file("a.ts", "old"), file("b.ts", "b"), file("c.ts", "c"), file("d.ts", "d")];
    let batch = StoreBatch { nodes: &nodes, edges: &edges, references: &refs, files: &files };
    assert_eq!(FileWrites::write_batch(&base, &batch).unwrap(), FileWrites::write_batch(&full, &batch).unwrap());
    // One reference parked, so the failed-reference reads have a row to compare and the pending ones keep one.
    let parked = [ReferenceKey::from(&refs[0])];
    base.park_references_by_key(&parked).unwrap();
    full.park_references_by_key(&parked).unwrap();
    assert_eq!(full.failed_references_from_nodes(&["b"], &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().len(), 1);
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    Pair { _dir: dir, full, layer }
}
#[test]
fn upserting_base_node_id_at_unshadowed_path_matches_full_store() {
    let (dir, base) = writer("equality-upsert-base-id");
    let full = Store::open_writer(&dir.join("full.db")).unwrap();
    base.fill_search_counts().unwrap();
    full.fill_search_counts().unwrap();
    let nodes = [node("a", "alpha", "a.ts", 1), node("x", "beta", "b.ts", 1)];
    let files = [file("a.ts", "a"), file("b.ts", "b")];
    let edges = [edge("a", "x", EdgeKind::Calls, Some(1)), edge("x", "a", EdgeKind::Calls, Some(2))];
    let before = StoreBatch { nodes: &nodes, files: &files, edges: &edges, ..Default::default() };
    assert_eq!(FileWrites::write_batch(&base, &before).unwrap(), FileWrites::write_batch(&full, &before).unwrap());
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    let nodes = [node("x", "renamed", "c.ts", 5)];
    let files = [file("c.ts", "c")];
    let after = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
    assert_eq!(FileWrites::write_batch(&layer, &after).unwrap(), FileWrites::write_batch(&full, &after).unwrap());
    assert!(layer.nodes_by_file("b.ts").unwrap().iter().all(|row| row.id != "x"));
    assert_eq!(layer.nodes_by_ids(&["x"]).unwrap(), nodes);
    assert_eq!(layer.counts().unwrap().nodes, 2);
    assert_eq!(layer.counts().unwrap().nodes, full.counts().unwrap().nodes);
    assert_eq!(layer.edges_in("x", &[]).unwrap(), [edges[0].clone()]);
    assert_eq!(layer.edges_out("x", &[]).unwrap(), [edges[1].clone()]);
    compare_reads(&full, layer);
}
#[test]
fn removed_duplicate_requeues_parked_base_references() {
    let (dir, base) = writer("equality-requeue");
    let full = Store::open_writer(&dir.join("full.db")).unwrap();
    base.fill_search_counts().unwrap();
    full.fill_search_counts().unwrap();
    let nodes = [node("a", "alpha", "a.ts", 1), node("b", "alpha", "b.ts", 1), node("c", "gamma", "c.ts", 1)];
    let files = [file("a.ts", "a"), file("b.ts", "b"), file("c.ts", "c")];
    let refs = [
        reference("a", "missing.alpha", "a.ts"),
        reference("a", "missing.beta", "a.ts"),
        reference("c", "still.pending", "c.ts"),
    ];
    let batch = StoreBatch { nodes: &nodes, files: &files, references: &refs, ..Default::default() };
    assert_eq!(FileWrites::write_batch(&base, &batch).unwrap(), FileWrites::write_batch(&full, &batch).unwrap());
    let keys = [ReferenceKey::from(&refs[0]), ReferenceKey::from(&refs[1])];
    assert_eq!(
        ReferenceWrites::park_references_by_key(&base, &keys).unwrap(),
        ReferenceWrites::park_references_by_key(&full, &keys).unwrap()
    );
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    assert_eq!(
        FileWrites::delete_file_rows(&layer, "b.ts").unwrap(),
        FileWrites::delete_file_rows(&full, "b.ts").unwrap()
    );
    assert_eq!(
        ReferenceWrites::requeue_parked_references(&layer, Some(&["alpha"])).unwrap(),
        ReferenceWrites::requeue_parked_references(&full, Some(&["alpha"])).unwrap()
    );
    assert_eq!(
        ReferenceWrites::requeue_parked_references_by_language(&layer, Language::Typescript, Some(&["beta"])).unwrap(),
        ReferenceWrites::requeue_parked_references_by_language(&full, Language::Typescript, Some(&["beta"])).unwrap()
    );
    compare_reads(&full, layer);
}

#[test]
fn three_deep_writes_match_one_full_store() {
    let p = pair("equality-three-deep");
    let nodes = [node("new", "new", "new.ts", 1)];
    let files = [file("new.ts", "new")];
    let batch = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
    assert_eq!(FileWrites::write_batch(&p.layer, &batch).unwrap(), FileWrites::write_batch(&p.full, &batch).unwrap());
    let top = LayeredStore::create(&p._dir.join("top.db"), Box::new(p.layer)).unwrap();
    assert_eq!(
        FileWrites::delete_file_rows(&top, "new.ts").unwrap(),
        FileWrites::delete_file_rows(&p.full, "new.ts").unwrap()
    );
    assert_eq!(
        FileWrites::delete_file_rows(&top, "a.ts").unwrap(),
        FileWrites::delete_file_rows(&p.full, "a.ts").unwrap()
    );
    compare_reads(&p.full, top);
}

#[test]
fn repeating_base_overrides_matches_full_store() {
    let p = pair("equality-repeat-override");
    let key = EdgeKey::from(&edge("b", "a", EdgeKind::Calls, Some(1)));
    let reference = ReferenceKey::from(&reference("c", "missing.beta", "c.ts"));
    for _ in 0..2 {
        assert_eq!(
            EdgeWrites::delete_edges_by_key(&p.layer, &[key.clone()]).unwrap(),
            EdgeWrites::delete_edges_by_key(&p.full, &[key.clone()]).unwrap()
        );
        assert_eq!(
            ReferenceWrites::park_references_by_key(&p.layer, &[reference.clone()]).unwrap(),
            ReferenceWrites::park_references_by_key(&p.full, &[reference.clone()]).unwrap()
        );
    }
    compare_reads(&p.full, p.layer);
}
