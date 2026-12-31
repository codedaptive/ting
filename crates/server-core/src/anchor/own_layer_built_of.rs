use ::store::{LayeredStore, StoreError};

pub fn own_layer_built_of(opened: &Option<Result<LayeredStore, StoreError>>) -> Option<bool> {
    match opened {
        // A known incompatible generation or pin needs the builder. An unreadable
        // version (zero) must still surface the open error.
        Some(Err(StoreError::SchemaVersion { found, .. })) if *found > 0 => Some(false),
        _ => super::own_layer_present_of(opened),
    }
}
