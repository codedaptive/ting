use super::fixtures::*;
use graph_data::{EdgeKey, StoreBatch};
use crate::{EdgeReads, EdgeWrites, FileWrites};
use shared_model::Edge;
use shared_model::EdgeKind::*;

/// Compare single-endpoint order with batched and full scans.
pub fn edge_reads<G: EdgeReads + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    assert!(g.edges_of_kind(&[]).unwrap().is_empty());
    let a = edge("a", "b", 8);
    let b = Edge { line: None, ..a.clone() };
    let c = Edge { kind: Contains, ..a.clone() };
    let d = edge("b", "a", 1);
    let out = edge("a", "z", 1);
    let incoming = edge("z", "b", 1);
    let col = Edge { column: Some(0), ..a.clone() };
    let edges = [out.clone(), incoming.clone(), c.clone(), d.clone(), col.clone(), a.clone(), b.clone()];
    g.write_batch(&StoreBatch { edges: &edges, ..Default::default() }).unwrap();
    assert_eq!(g.edges_of_kind(&[]).unwrap(), edges);
    assert_eq!(g.edges_of_kind(&[Contains, Contains]).unwrap(), [c.clone()]);
    assert_eq!(g.edges_out("a", &[]).unwrap(), [b.clone(), a.clone(), col.clone(), out.clone(), c.clone()]);
    assert_eq!(g.edges_in("b", &[]).unwrap(), [b.clone(), a.clone(), col.clone(), incoming.clone(), c.clone()]);
    assert_eq!(g.edges_out("a", &[Contains]).unwrap(), [c.clone()]);
    assert_eq!(g.edges_in("b", &[Contains]).unwrap(), [c.clone()]);
    assert!(g.edges_out("missing", &[]).unwrap().is_empty());
    assert!(g.edges_in("missing", &[]).unwrap().is_empty());
    assert!(g.edges_out_of(&[], &[]).unwrap().is_empty());
    assert!(g.edges_into(&[], &[]).unwrap().is_empty());
    let ids = ["b", "a", "a", "unknown"];
    assert_eq!(g.edges_out_of(&ids, &[]).unwrap(), [out, col.clone(), a.clone(), b.clone(), c.clone(), d.clone()]);
    assert_eq!(g.edges_into(&ids, &[]).unwrap(), [d, incoming, col, a, b, c.clone()]);
    assert_eq!(g.edges_into(&ids, &[Contains]).unwrap(), [c.clone()]);
    assert_eq!(g.edges_out_of(&ids, &[Contains]).unwrap(), [c]);
}

/// Check watermark movement and deletion by the complete edge key.
pub fn edge_writes<G: EdgeReads + EdgeWrites + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    let empty = g.max_edge_id().unwrap();
    assert_eq!(g.delete_edges_by_key(&[]).unwrap(), 0);
    let a = edge("a", "b", 1);
    let b = Edge { column: Some(0), ..a.clone() };
    g.write_batch(&StoreBatch { edges: &[a.clone()], ..Default::default() }).unwrap();
    let first = g.max_edge_id().unwrap();
    assert!(first > empty);
    g.write_batch(&StoreBatch { edges: &[b.clone()], ..Default::default() }).unwrap();
    assert!(g.max_edge_id().unwrap() > first);
    let key = EdgeKey::from(&b);
    assert_eq!(g.delete_edges_by_key(&[key.clone(), key.clone()]).unwrap(), 1);
    assert_eq!(g.delete_edges_by_key(&[key]).unwrap(), 0);
    assert_eq!(g.max_edge_id().unwrap(), first);
    assert_eq!(g.edges_of_kind(&[]).unwrap(), [a.clone()]);
    assert_eq!(g.delete_edges_by_key(&[EdgeKey::from(&a)]).unwrap(), 1);
    assert_eq!(g.max_edge_id().unwrap(), empty);
}
