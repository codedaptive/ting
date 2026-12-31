use ::store::{LayeredStore, StoreError};

/// Status reports the build state even when the existing layer needs a format rebuild.
pub fn own_layer_present_of(opened: &Option<Result<LayeredStore, StoreError>>) -> Option<bool> {
    opened.as_ref().map(|opened| !matches!(opened, Err(StoreError::NoIndex { .. })))
}
