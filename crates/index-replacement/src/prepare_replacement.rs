//! `prepare_replacement`: add to a re-extracted file's bundle what other files' edges into it become.

use std::collections::HashSet;

use crate::incoming_edges::incoming_edges;
use crate::reattach_edges::reattach_edges;
use crate::replacement_report::ReplacementReport;
use graph_api::EdgeReads;
use graph_api::NodeReads;
use graph_data::GraphError;
use index_extract::FileBundle;

/// The fork's `storeExtractionResult` for a file a sync extracted again, before the write: reads the edges other
/// files have into the file's stored nodes (except from files in `rewritten`, see `incoming_edges`) and adds to
/// `bundle` the edges moved onto the new nodes and the references resurrected for the ones that could not be moved.
/// Reads only: the file's old rows are deleted in the transaction that writes the bundle (`replace_bundles`), so a
/// reader never sees the file absent or half-written. A file with nothing stored (a new one) adds nothing.
pub(super) fn prepare_replacement<S: NodeReads + EdgeReads + ?Sized>(
    store: &S,
    bundle: &mut FileBundle,
    rewritten: &HashSet<String>,
) -> Result<ReplacementReport, GraphError> {
    let (prior, incoming) = incoming_edges(store, &bundle.path, rewritten)?;
    let (edges, references) = reattach_edges(incoming, &prior, &bundle.nodes);
    let report = ReplacementReport {
        edges_reattached: edges.len(),
        references_resurrected: references.len(),
    };
    bundle.edges.extend(edges);
    bundle.references.extend(references);
    Ok(report)
}
