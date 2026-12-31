use super::is_overlay_layer::is_overlay_layer;
use ::resolve::synthesis::{synthesis_due, SYNTHESIS_PENDING_KEY};
use ::store::{Store, StoreError};

pub(super) fn sync_synthesis_due(store: &Store) -> Result<bool, StoreError> {
    if is_overlay_layer(store)? {
        return Ok(store.own_metadata(SYNTHESIS_PENDING_KEY)?.as_deref() == Some("1"));
    }
    synthesis_due(store)
}
