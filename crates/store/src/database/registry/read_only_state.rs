use std::path::Path;

use super::{Registry, RegistryState};
use crate::StoreError;

impl Registry {
    pub fn read_only_state(state_dir: &Path) -> Result<Option<RegistryState>, StoreError> {
        match Registry::status_state(state_dir) {
            Ok(state) => Ok(Some(state)),
            Err(StoreError::NoIndex { .. } | StoreError::SchemaVersion { .. }) => Ok(None),
            Err(error) if error.is_busy() => Ok(None),
            Err(error) => Err(error),
        }
    }
}
