use std::sync::Arc;

use persistence_kit::RowStore;

use ::shared::Edge;

use super::content_paths::content_paths;
use super::overlay_base::OverlayBase;
use super::shadow_with_paths::shadow_with_paths;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_edge_keys::visible_base_edge_keys;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::write_rows::write_rows;

pub(in crate::database) fn write_merged_rows(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &mut Arc<ShadowedReads>,
    batch: &StoreBatch,
) -> Result<BatchReport, StoreError> {
    let (content, stat) = content_paths(base, batch)?;
    shadow_with_paths(base, shadow, &content, &stat)?;
    let shown = visible_base_edge_keys(base, shadow, batch.edges.iter().map(|edge| edge.source.as_str()))?;
    let (held, edges): (Vec<&Edge>, Vec<&Edge>) =
        batch.edges.iter().partition(|edge| shown.contains_key(&EdgeKey::from(*edge)));
    let edges: Vec<Edge> = edges.into_iter().cloned().collect();
    let mut report = write_rows(rows, &StoreBatch { edges: &edges, ..*batch })?;
    report.duplicate_edges += held.len();
    Ok(report)
}
