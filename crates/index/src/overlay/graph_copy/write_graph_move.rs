use std::collections::HashSet;

use super::super::move_below::{MoveWork, SourcedEdge};
use super::super::return_to_base::return_to_base;
use super::move_sets::MoveSets;
use super::sourced_edges::sourced_edges;
use crate::engine::{resurrect_stale_resolution_edges, RETRY_PER_MODULE_CEILING, RETRY_PER_NAME_CEILING};
use ::shared::{resurrect_ref_from_dropped_edge, UnresolvedReference};
use ::store::layer_file::{EdgeOverride, LayerFileWrites, OverrideCause};
use ::store::{EdgeKey, OverlayBase, ReferenceKey, Store, StoreBatch, StoreError};

pub(super) fn write_graph_move(
    copy: &Store,
    work: &MoveWork,
    sets: &MoveSets,
    below_then: &dyn OverlayBase,
    held: &[SourcedEdge],
    stamp: i64,
) -> Result<(), StoreError> {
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
    if !sets.config_parked.is_empty() {
        drop_newly_parked_edges(copy, below_then, &sets.config_parked, held)?;
    }
    let names: Vec<String> = work.resolve_names.union(&sets.config_definition_names).cloned().collect();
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

fn drop_newly_parked_edges(
    copy: &Store,
    below_then: &dyn OverlayBase,
    parked: &HashSet<ReferenceKey>,
    held: &[SourcedEdge],
) -> Result<(), StoreError> {
    let key = |row: &SourcedEdge| {
        resurrect_ref_from_dropped_edge(&row.edge, &row.file, row.language).as_ref().map(ReferenceKey::from)
    };
    let sources: Vec<_> = parked.iter().map(|reference| reference.from_node_id.as_str()).collect();
    let previous = below_then.edges_out_of(&sources, &[])?;
    let mut changed = HashSet::new();
    let mut hidden = Vec::new();
    for row in sourced_edges(below_then, previous)? {
        if let Some(reference) = key(&row).filter(|reference| parked.contains(reference)) {
            changed.insert(reference);
            hidden.push(EdgeKey::from(&row.edge));
        }
    }
    if hidden.is_empty() {
        return Ok(());
    }
    let replacements: Vec<_> = held
        .iter()
        .filter(|row| key(row).is_some_and(|reference| changed.contains(&reference)))
        .map(|row| EdgeKey::from(&row.edge))
        .collect();
    LayerFileWrites::drop_own_edges(copy, &replacements)?;
    LayerFileWrites::drop_edge_overrides(copy, &hidden)?;
    Ok(())
}
