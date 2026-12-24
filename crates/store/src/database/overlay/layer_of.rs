use super::layered_store::LayeredStore;
use crate::{Store, StoreError};

pub(super) fn layer_of(store: &Store) -> Result<&LayeredStore, StoreError> {
    store.layer.as_deref().ok_or_else(|| StoreError::NotAnOverlay {
        path: store.path.clone(),
    })
}
