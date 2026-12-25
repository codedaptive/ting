use std::collections::HashSet;

use ::store::layer_file::{LayerFileReads, LayerFileWrites};
use ::store::{Store, StoreError};

pub(super) struct EditScope<'a> {
    pub(super) rewritten: &'a HashSet<String>,
    pub(super) layer: Option<&'a dyn LayerFileWrites>,
}

impl<'a> EditScope<'a> {
    pub(super) fn new(store: &'a Store, rewritten: &'a HashSet<String>) -> Result<Self, StoreError> {
        let layer: Option<&dyn LayerFileWrites> = match store.layer_identity() {
            Ok(_) => Some(store),
            Err(StoreError::NotAnOverlay { .. }) => None,
            Err(error) => return Err(error),
        };
        Ok(Self { rewritten, layer })
    }
}
