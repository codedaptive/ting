use super::{
    classify_moved_paths, layers_below_moved::layers_below_moved, must_build_again,
    write_moved_keys::write_moved_keys, write_moved_paths::write_moved_paths,
    MoveInputs, MoveOutcome, MoveWork,
};
use store::layer_file::{LayerFileReads, LayerFileWrites};
use store::StoreError;

pub(crate) fn catch_up_over_move(
    layer: &dyn LayerFileReads,
    writes: &dyn LayerFileWrites,
    inputs: &MoveInputs<'_>,
) -> Result<MoveOutcome, StoreError> {
    let recorded = layer.layers_below_nearest_first()?;
    if !layers_below_moved(&recorded, inputs.below_now) {
        return Ok(MoveOutcome::Current);
    }
    let old_digest = recorded.first().map(|p| p.scope_digest.as_str());
    let Some(parent) = inputs.below_now.first() else {
        return Ok(MoveOutcome::BuildAgain);
    };
    if must_build_again(inputs.moved, old_digest, &parent.scope_digest) {
        return Ok(MoveOutcome::BuildAgain);
    }
    let Some(moved) = inputs.moved else {
        return Ok(MoveOutcome::BuildAgain);
    };
    let held_before = layer.held_paths()?.into_iter().map(|p| p.path)
        .chain(layer.tombstones()?).collect();
    let classes = classify_moved_paths(moved, &held_before, &|p| {
        (inputs.own_blob)(p) != (inputs.below_blob)(p)
    });
    let hidden = layer.hides()?.hidden_edges;
    let edges = layer.edge_overrides()?;
    let references = layer.reference_overrides()?;
    if !inputs.reaches_layer(moved, &classes, &hidden, &edges, &references) {
        writes.replace_layers_below(inputs.below_now)?;
        return Ok(MoveOutcome::Recorded);
    }
    let (dropped_edge_overrides, dropped_reference_overrides, key_moves, edges_back, hidden_back) =
        write_moved_keys(writes, inputs, moved, &classes, &hidden, &edges, &references)?;
    let (path_writes, causes_left, unpaired_incoming) =
        write_moved_paths(layer, writes, inputs, &classes, &held_before)?;
    Ok(MoveOutcome::Reached(MoveWork {
        resolve_names: inputs
            .delta_below
            .union(&inputs.reach.target_names)
            .chain(inputs.layer_delta_before.symmetric_difference(inputs.layer_delta_after))
            .chain(inputs.layer_reference_names.intersection(inputs.layer_view_changed_definition_names))
            .chain(dropped_reference_overrides.iter().map(|r| &r.hidden.reference_name))
            .cloned()
            .collect(),
        classes,
        dropped_edge_overrides,
        dropped_reference_overrides,
        edges_back,
        hidden_back,
        unpaired_incoming,
        key_moves,
        path_writes,
        causes_left,
        resolve_languages: inputs
            .config_languages_moved
            .union(&inputs.reach.unknown)
            .chain(inputs.config_languages_before.symmetric_difference(inputs.config_languages_after))
            .chain(inputs.layer_view_changed_config_languages)
            .copied()
            .collect(),
        record_last: inputs.below_now.to_vec(),
    }))
}
