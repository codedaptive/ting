use std::collections::HashSet;

use super::super::move_below::MoveWork;
use super::super::return_to_base::return_to_base;
use crate::engine::{resurrect_stale_resolution_edges, RETRY_PER_MODULE_CEILING, RETRY_PER_NAME_CEILING};
use ::shared::{resurrect_ref_from_dropped_edge, UnresolvedReference};
use ::store::layer_file::{EdgeOverride, LayerFileWrites, OverrideCause};
use ::store::{EdgeKey, Store, StoreBatch, StoreError};

pub(super) fn write_graph_move(copy: &Store, work: &MoveWork, stamp: i64) -> Result<(), StoreError> {
    let references: Vec<UnresolvedReference> = work
        .edges_back
        .iter()
        .chain(&work.hidden_back)
        .chain(&work.unpaired_incoming)
        .filter_map(|row| resurrect_ref_from_dropped_edge(&row.edge, &row.file, row.language))
        .collect();
    if !references.is_empty() {
        copy.write_batch(&StoreBatch { references: &references, ..StoreBatch::default() })?;
    }
    let hidden: Vec<EdgeOverride> = work
        .unpaired_incoming
        .iter()
        .map(|row| EdgeOverride {
            hidden: EdgeKey::from(&row.edge),
            causes: [OverrideCause::UnpairedNode(row.edge.target.clone())].into(),
        })
        .collect();
    if !hidden.is_empty() {
        LayerFileWrites::replace_edge_overrides(copy, &hidden)?;
    }
    let leaving: Vec<String> = work.classes.leave.iter().cloned().collect();
    if !leaving.is_empty() {
        return_to_base(copy, &leaving, stamp)?;
    }
    let names: Vec<String> = work.resolve_names.iter().cloned().collect();
    if !names.is_empty() {
        resurrect_stale_resolution_edges(copy, &names, &HashSet::new(), None)?;
        copy.requeue_retryable_parked_references(
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
            RETRY_PER_NAME_CEILING,
            RETRY_PER_MODULE_CEILING,
        )?;
    }
    LayerFileWrites::replace_layers_below(copy, &work.record_last)
}
