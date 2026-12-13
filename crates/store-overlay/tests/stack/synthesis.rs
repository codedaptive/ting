use crate::compare::compare_reads;
use crate::fixtures::*;
use shared::{Edge, EdgeKind};
use store_handle::Store;
use store_overlay::LayeredStore;
use store_graph_adapter::native::{FileWrites, SynthesisWrites};
use store_types::StoreBatch;
fn synthesized(source: &str, target: &str, line: u32) -> Edge {
    let mut result = edge(source, target, EdgeKind::Calls, Some(line));
    result.metadata = Some(serde_json::json!({"synthesizedBy":"test"}).as_object().unwrap().clone());
    result
}

#[test]
fn whole_graph_synthesis_replace_matches_full_store() {
    let (dir, base) = writer("equality-synthesis");
    let full = Store::open_writer(&dir.join("full.db")).unwrap();
    base.fill_search_counts().unwrap();
    full.fill_search_counts().unwrap();
    let nodes = [node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1)];
    let files = [file("a.ts", "a"), file("b.ts", "b")];
    let batch = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
    assert_eq!(FileWrites::write_batch(&base, &batch).unwrap(), FileWrites::write_batch(&full, &batch).unwrap());
    let old = [synthesized("a", "b", 1)];
    assert_eq!(
        SynthesisWrites::replace_synthesized_edges(&base, &old, &["a.ts"]).unwrap(),
        SynthesisWrites::replace_synthesized_edges(&full, &old, &["a.ts"]).unwrap()
    );
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    let new = [synthesized("b", "a", 2)];
    assert_eq!(
        SynthesisWrites::replace_synthesized_edges(&layer, &new, &["b.ts"]).unwrap(),
        SynthesisWrites::replace_synthesized_edges(&full, &new, &["b.ts"]).unwrap()
    );
    compare_reads(&full, layer);
}
