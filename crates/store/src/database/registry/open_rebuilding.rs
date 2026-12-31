use std::path::Path;
use std::sync::Mutex;

use super::cannot_be_read::cannot_be_read;
use super::open_storage::open_storage;
use super::registry_metadata::registry_metadata;
use super::storage_slot::StorageSlot;
use super::Registry;
use crate::database::base::file_error::file_error;
use crate::location::{registry_file_path, remove_database_files};
use crate::StoreError;

impl Registry {
    pub fn open_rebuilding(state_dir: &Path, now: i64) -> Result<Self, StoreError> {
        let path = registry_file_path(state_dir);
        match Self::open(state_dir) {
            Err(error) if cannot_be_read(&path, &error) => {}
            result => return result,
        }
        remove_database_files(&path).map_err(|error| file_error(&path, error))?;
        Ok(Self {
            storage: Mutex::new(StorageSlot::Open(open_storage(state_dir, Some(now))?)),
            opened_file: registry_metadata(&path)?,
            state_dir: state_dir.to_owned(),
        })
    }
}
