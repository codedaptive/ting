//! `drive_phases`: the two-phase keyset loop the store drivers share.

use ::shared_model::UnresolvedReference;
use graph_data::GraphError;

/// Walks the pending references in two phases, prerequisites (imports, extends, implements) first and every other
/// kind second, so the second phase resolves against the edges the first one wrote. Each phase starts its cursor
/// at row id 0 and asks `next(after, limit, prerequisites)` for the next batch, with `limit` at least 1; each
/// non-empty batch goes to `each`, and the cursor moves to its last row id. A phase ends on an empty batch, or on
/// one whose last row has no row id, which is not delivered (the cursor could not advance past it).
///
/// Errors: the first error from `next` or `each`, after the batches before it were delivered.
pub(crate) fn drive_phases(
    batch_size: usize,
    next: &mut dyn FnMut(i64, usize, bool) -> Result<Vec<UnresolvedReference>, GraphError>,
    each: &mut dyn FnMut(&[UnresolvedReference]) -> Result<(), GraphError>,
) -> Result<(), GraphError> {
    for prerequisites in [true, false] {
        let mut after = 0;
        loop {
            let batch = next(after, batch_size.max(1), prerequisites)?;
            let Some(last) = batch.last().and_then(|r| r.row_id) else {
                break;
            };
            after = last;
            each(&batch)?;
        }
    }
    Ok(())
}
