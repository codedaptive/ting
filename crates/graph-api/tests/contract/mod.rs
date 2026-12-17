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

/// Read-only graphs must refuse mutations even when the inputs are empty.
pub fn reject_writes(reader: &dyn crate::IndexWrite) {
    use crate::*;
    assert_eq!(FileWrites::write_batch(reader, &StoreBatch::default()), Err(GraphError::ReadOnly));
    assert_eq!(FileWrites::delete_file_rows(reader, "missing"), Err(GraphError::ReadOnly));
    assert_eq!(FileWrites::replace_file_rows(reader, &[], &StoreBatch::default()), Err(GraphError::ReadOnly));
    assert_eq!(EdgeWrites::delete_edges_by_key(reader, &[]), Err(GraphError::ReadOnly));
    assert_eq!(MetadataWrites::set_metadata(reader, "key", "value", 1), Err(GraphError::ReadOnly));
    assert_eq!(ReferenceWrites::delete_references_by_key(reader, &[]), Err(GraphError::ReadOnly));
    assert_eq!(SynthesisWrites::replace_synthesized_edges(reader, &[], &[]), Err(GraphError::ReadOnly));
}

/// Register each full graph contract separately. The factory opens independent graphs by ordinal.
#[macro_export]
macro_rules! full_graph_contracts {
    ($factory:expr) => {
        $crate::full_graph_contracts!(@cases $factory;
            node_reads, edge_reads, file_reads, count_reads, catalog_reads, file_writes, edge_writes,
            index_layer, layer_depth, layer_stamps, layered_row_ids, failed_parse_count_at,
            reference_reads, reference_writes, failed_references_base, sync_reads, metadata_writes,
            synthesis_writes, segment_vocab_reads, stats_reads, top_level_signature_nodes,
            top_level_signature_reads, overlay_base, index_read
        );
    };
    (@cases $factory:expr; $($name:ident),*) => {$(
        #[test]
        fn $name() {
            let open = ($factory)(stringify!($name));
            let next = std::cell::Cell::new(0usize);
            $crate::contract::$name(|| {
                next.set(next.get() + 1);
                open(next.get())
            });
        }
    )*};
}
