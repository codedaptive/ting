//! `sync_synthesis_due`: whether a sync marks synthesis pending before it writes anything.

use ::resolve_synthesis::synthesis_due;
use ::store::schema::{LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
use ::store::{Store, StoreError};

/// True on an overlay write handle (its own `LAYER_KIND_KEY` metadata, which the handle answers before the base's),
/// without asking `synthesis_due`: the handle's synthesis checks err toward due (`SyncReads for LayeredStore`,
/// crates/store), so an overlay's sync marks synthesis due. Any other store asks `synthesis_due` (a flag left
/// set, or references pending).
pub fn sync_synthesis_due(store: &Store) -> Result<bool, StoreError> {
    if store.metadata(LAYER_KIND_KEY)?.as_deref() == Some(LAYER_KIND_OVERLAY) {
        return Ok(true);
    }
    synthesis_due(store).map_err(Into::into)
}
