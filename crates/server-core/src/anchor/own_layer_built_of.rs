use ::store::{LayeredStore, StoreError};

pub fn own_layer_built_of(opened: &Option<Result<LayeredStore, StoreError>>) -> Option<bool> {
    opened.as_ref().map(|opened| !matches!(opened, Err(StoreError::NoIndex { .. })))
}
