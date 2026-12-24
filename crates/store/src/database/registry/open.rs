use std::path::Path;
use std::sync::Mutex;

use super::check_registry_file::check_registry_file;
use super::open_storage::open_storage;
use super::registry_metadata::registry_metadata;
use super::storage_slot::StorageSlot;
use super::Registry;
use crate::location::registry_file_path;
use crate::StoreError;

impl Registry {
    pub fn open(state_dir: &Path) -> Result<Self, StoreError> {
        let path = registry_file_path(state_dir);
        let opened_file = registry_metadata(&path)?;
        let storage = open_storage(state_dir, None);
        check_registry_file(&path, &opened_file)?;
        Ok(Self {
            storage: Mutex::new(StorageSlot::Open(storage?)),
            opened_file,
            state_dir: state_dir.to_owned(),
        })
    }
}
