use std::path::Path;

use persistence_kit::Storage;

use super::read::read_settled_state;
use super::status_storage::status_storage;
use super::{Registry, RegistryState};
use crate::StoreError;

impl Registry {
    pub fn status_state(state_dir: &Path) -> Result<RegistryState, StoreError> {
        let storage = status_storage(state_dir)?;
        read_settled_state(storage.row_store().as_ref())
    }
}
