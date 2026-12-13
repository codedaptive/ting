//! `write_merged_rows`: write a batch into an overlay, an edge the base already shows counted as a duplicate.

use crate::content_paths;
use crate::shadow_with_paths;
use persistence_kit::RowStore;
use shared::Edge;
use store_kit::StoreError;
use store_shadow::visible_base_edge_keys;
use store_shadow::ShadowedReads;
use store_graph_adapter::native::OverlayBase;
use store_types::BatchReport;
use store_types::EdgeKey;
use store_types::StoreBatch;
use store_writes::write_rows;

/// Write `batch` on `rows` (the caller's overlay transaction) as `write_rows` does, over a base of which `shadow`
/// hides what the overlay hides before the batch. A batch `files` row `content_paths` classes as content (its
/// `content_hash` differs from the base's record at its path, the base lacks one, or its path has nodes in the batch)
/// content-shadows the path, so the base edges at that path's nodes are hidden once it is written; any other is a
/// stat record, which replaces the base's file record and leaves the base's content at its path visible, since a
/// single index's same-content file write keeps its rows and a merged answer equals one index synced with the same
/// changes (server spec rule 11); a path already content-shadowed (tombstoned) stays so (`shadow_with_paths`). An
/// edge whose key a base edge still shows is not written and is counted in `duplicate_edges`, as a single index keeps the
/// edge it already holds. The rest is the overlay's own `write_rows`, whose counts it reports.
pub fn write_merged_rows(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    batch: &StoreBatch,
) -> Result<BatchReport, StoreError> {
    let (content, stat) = content_paths(base, batch)?;
    let shadow = shadow_with_paths(base, shadow, &content, &stat)?;
    let shown = visible_base_edge_keys(base, &shadow, batch.edges.iter().map(|edge| edge.source.as_str()))?;
    let (held, edges): (Vec<&Edge>, Vec<&Edge>) =
        batch.edges.iter().partition(|edge| shown.contains(&EdgeKey::from(*edge)));
    let edges: Vec<Edge> = edges.into_iter().cloned().collect();
    let mut report = write_rows(rows, &StoreBatch { edges: &edges, ..*batch })?;
    report.duplicate_edges += held.len();
    Ok(report)
}
