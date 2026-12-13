//! `endpoint_id`: the node id an edge or reference row points at.

use super::arena_str::arena_str;
use ::kernel::buffers::NONE;
use extract_base_control::KernelError;

/// The id of node row `idx`, or, when `idx` is `NONE`, the id string at `str_at` in `row` (an endpoint the walker
/// names by id rather than by row: a node in another file, or one it did not emit as a row).
pub(crate) fn endpoint_id(idx: u32, arena: &[u8], row: &[u8], str_at: usize, ids: &[String]) -> Result<String, KernelError> {
    if idx == NONE {
        return arena_str(arena, row, str_at)?
            .ok_or_else(|| KernelError::Decode("endpoint with neither a node row nor an id string".to_string()));
    }
    ids.get(idx as usize)
        .cloned()
        .ok_or_else(|| KernelError::Decode(format!("endpoint row {idx} past the {} node rows", ids.len())))
}
