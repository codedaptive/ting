use super::fixtures::*;
use crate::{FileWrites, IndexRead, IndexWrite, OverlayBase, TopLevelSignatureNodes, TopLevelSignatureReads};
use graph_data::StoreBatch;
use shared_model::{Language, Node, NodeKind};

fn signatures(g: &impl FileWrites) -> Node {
    let a = Node { qualified_name: "A".into(), signature: Some("fn A(Ty)".into()), ..node("a", "A", "a.rs") };
    let nested = Node { signature: a.signature.clone(), ..node("b", "A", "b.rs") };
    let plain = Node { qualified_name: "C".into(), ..node("c", "C", "c.rs") };
    g.write_batch(&StoreBatch { nodes: &[nested, plain, a.clone()], ..Default::default() }).unwrap();
    a
}

/// Return matching signatures only for top-level declarations.
pub fn top_level_signature_reads<G: TopLevelSignatureReads + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    signatures(&g);
    let k = [NodeKind::Function];
    let l = [Language::Rust];
    let read = |k: &[NodeKind], l: &[Language], n: &[&str]| g.top_level_signatures_mentioning(k, l, n).unwrap();
    assert_eq!(read(&k, &l, &["Ty", "A"]), ["fn A(Ty)"]);
    assert!(read(&k, &l, &["ty"]).is_empty());
    assert!(read(&[], &l, &["Ty"]).is_empty());
    assert!(read(&k, &[], &["Ty"]).is_empty());
    assert!(read(&k, &l, &[]).is_empty());
}

/// Return the original nodes for the same signature predicate.
pub fn top_level_signature_nodes<G: TopLevelSignatureNodes + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    let a = signatures(&g);
    let k = [NodeKind::Function];
    let l = [Language::Rust];
    assert_eq!(g.top_level_signature_nodes(&k, &l, &["Ty"]).unwrap(), [a]);
    assert!(g.top_level_signature_nodes(&k, &l, &[]).unwrap().is_empty());
    assert!(g.top_level_signature_nodes(&k, &[Language::Python], &["Ty"]).unwrap().is_empty());
    assert!(g.top_level_signature_nodes(&[NodeKind::Class], &l, &["Ty"]).unwrap().is_empty());
}

/// Exercise the composite interfaces as trait objects through a single graph.
pub fn overlay_base<G: OverlayBase + IndexWrite>(make: impl Fn() -> G) {
    let g = make();
    let writer: &dyn IndexWrite = &g;
    writer.write_batch(&StoreBatch { nodes: &[node("a", "A", "a.rs")], ..Default::default() }).unwrap();
    let reader: &dyn IndexRead = &g;
    assert_eq!(reader.counts().unwrap().nodes, 1);
    let base: &dyn OverlayBase = &g;
    assert_eq!(base.distinct_node_names().unwrap(), ["A"]);
}
