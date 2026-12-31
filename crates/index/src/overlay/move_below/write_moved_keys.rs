use super::{
    key_moves::KeyMoves, move_keys::move_keys, overrides_from_moved::overrides_from_moved,
    write_key_moves::write_key_moves, MoveInputs, MovedPathClasses, SourcedEdge,
};
use std::collections::{BTreeSet, HashSet};
use store::layer_file::{EdgeOverride, LayerFileWrites, ReferenceOverride};
use store::{EdgeKey, StoreError};

type Changes = (Vec<EdgeOverride>, Vec<ReferenceOverride>, KeyMoves, Vec<SourcedEdge>, Vec<SourcedEdge>);

pub(super) fn write_moved_keys(
    writes: &dyn LayerFileWrites,
    inputs: &MoveInputs<'_>,
    moved: &BTreeSet<String>,
    classes: &MovedPathClasses,
    hidden: &[EdgeKey],
    edges: &[EdgeOverride],
    references: &[ReferenceOverride],
) -> Result<Changes, StoreError> {
    let (dropped_edge_overrides, dropped_reference_overrides) =
        overrides_from_moved(edges, references, inputs.node_file, moved);
    (inputs.begin)()?;
    if !dropped_edge_overrides.is_empty() {
        writes.drop_edge_overrides(&dropped_edge_overrides.iter().map(|e| e.hidden.clone()).collect::<Vec<_>>())?;
    }
    if !dropped_reference_overrides.is_empty() {
        writes.drop_reference_overrides(&dropped_reference_overrides.iter().map(|r| r.hidden.clone()).collect::<Vec<_>>())?;
    }
    let held_keys: Vec<_> = inputs.held_edges.iter().map(|row| EdgeKey::from(&row.edge)).collect();
    let key_moves = move_keys(inputs, moved, classes, hidden, &held_keys);
    let hidden_back = key_moves.dropped_overrides.iter().map(inputs.hidden_edge_then)
        .collect::<Result<Vec<_>, _>>()?;
    write_key_moves(writes, &key_moves)?;
    let back: HashSet<_> = key_moves.back_to_reference.iter().collect();
    let edges_back = inputs.held_edges.iter().zip(&held_keys)
        .filter(|(_, key)| back.contains(*key)).map(|(edge, _)| edge.clone()).collect();
    Ok((dropped_edge_overrides, dropped_reference_overrides, key_moves, edges_back, hidden_back))
}
