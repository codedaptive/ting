use ::resolve::synthesis::{synthesis_due, SYNTHESIS_PENDING_KEY};
use ::store::schema::{LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
use ::store::{Store, StoreError};

pub(super) fn sync_synthesis_due(store: &Store) -> Result<bool, StoreError> {
    if store.metadata(LAYER_KIND_KEY)?.as_deref() == Some(LAYER_KIND_OVERLAY) {
        return Ok(store.metadata(SYNTHESIS_PENDING_KEY)?.as_deref() == Some("1"));
    }
    synthesis_due(store)
}
