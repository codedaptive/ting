use ::store::schema::{LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
use ::store::{Store, StoreError};

pub(super) fn is_overlay_layer(store: &Store) -> Result<bool, StoreError> {
    Ok(store.metadata(LAYER_KIND_KEY)?.as_deref() == Some(LAYER_KIND_OVERLAY))
}
