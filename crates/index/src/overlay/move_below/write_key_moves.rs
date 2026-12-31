use super::key_moves::KeyMoves;
use store::{layer_file::LayerFileWrites, StoreError};

pub(super) fn write_key_moves(writes: &dyn LayerFileWrites, moves: &KeyMoves) -> Result<(), StoreError> {
    if !moves.moved_hidden.is_empty() {
        writes.retarget_edge_overrides(&moves.moved_hidden)?;
    }
    if !moves.dropped_overrides.is_empty() {
        writes.drop_edge_overrides(&moves.dropped_overrides)?;
    }
    if !moves.moved_held.is_empty() {
        writes.retarget_own_edges(&moves.moved_held)?;
    }
    if !moves.back_to_reference.is_empty() {
        writes.drop_own_edges(&moves.back_to_reference)?;
    }
    Ok(())
}
