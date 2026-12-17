//! `with_bundle_batch`: file bundles lent to a store write as one `StoreBatch`.

use crate::file_bundle::FileBundle;
use graph_data::StoreBatch;

/// Calls `write` with every bundle's nodes, edges, references and record as one `StoreBatch`, in bundle order. One
/// bundle is lent from its own rows; several are gathered (cloned) into one batch first. Bundles with no record
/// (`Skipped`, `ReadError`) add no file row. What `write` returns is returned.
pub fn with_bundle_batch<T>(bundles: &[FileBundle], write: impl FnOnce(&StoreBatch) -> T) -> T {
    if let [one] = bundles {
        return write(&StoreBatch {
            nodes: &one.nodes,
            edges: &one.edges,
            references: &one.references,
            files: one.record.as_slice(),
        });
    }
    let nodes: Vec<_> = bundles.iter().flat_map(|b| b.nodes.iter().cloned()).collect();
    let edges: Vec<_> = bundles.iter().flat_map(|b| b.edges.iter().cloned()).collect();
    let references: Vec<_> = bundles.iter().flat_map(|b| b.references.iter().cloned()).collect();
    let files: Vec<_> = bundles.iter().filter_map(|b| b.record.clone()).collect();
    write(&StoreBatch {
        nodes: &nodes,
        edges: &edges,
        references: &references,
        files: &files,
    })
}
