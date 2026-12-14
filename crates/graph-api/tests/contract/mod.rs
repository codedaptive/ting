//! Each contract takes a factory for an independent, empty graph.

mod edges;
mod files;
mod fixtures;
mod nodes;
pub use edges::{edge_reads, edge_writes};
pub use files::{count_reads, file_reads, file_writes};
pub use nodes::{catalog_reads, node_reads};
mod layers;
mod project;
pub use project::*;
mod references;
mod signatures;
mod sync;
pub use layers::*;
pub use references::*;
pub use signatures::*;
pub use sync::*;

/// Distinguish identical pending rows and commit their outcomes with the surviving edge.
/// Supply a writer that refuses the two distinct edges at lines 2 and 3 together.
pub fn commit_resolution(graph: &(impl crate::IndexRead + crate::FileWrites), commit: &crate::CommitResolution<'_>) {
    use fixtures::{edge, node, reference};
    let r = reference("run");
    graph.write_batch(&crate::StoreBatch {
        nodes: &[node("a", "A", "a.rs"), node("b", "run", "b.rs")],
        references: &[r.clone(), r.clone(), r],
        ..Default::default()
    }).unwrap();
    let pending = || graph.pending_references_after(0, 10, None).unwrap();
    let rows = pending();
    let id = rows[0].row_id.unwrap();
    let e = edge("a", "b", 2);
    // The failed transaction requests all three mutations. No prefix may become visible.
    let revision = graph.content_revision().unwrap();
    assert!(commit(&[e.clone(), edge("a", "b", 3)], &[id], &rows[1..2]).is_err());
    assert_eq!(pending(), rows);
    assert!(graph.failed_references_named(&["run"]).unwrap().is_empty());
    assert!(graph.edges_out("a", &[]).unwrap().is_empty());
    assert_eq!(graph.content_revision().unwrap(), revision);
    let report = commit(&[e.clone(), e.clone()], &[id, id], &rows[1..2]).unwrap();
    assert_eq!((report.written.edges, report.written.duplicate_edges), (1, 1));
    assert_eq!((report.deleted, report.parked), (1, 1));
    assert_eq!(pending(), rows[2..]);
    assert_eq!(graph.edges_out("a", &[]).unwrap(), [e]);
    let failed = graph.failed_references_named(&["run"]).unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].0.row_id, rows[1].row_id);
    let report = commit(&[], &[id], &[shared_model::UnresolvedReference::default()]).unwrap();
    assert_eq!(report, Default::default());
    assert_eq!(pending(), rows[2..]);
}
