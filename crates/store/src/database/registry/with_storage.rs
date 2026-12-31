use persistence_kit::SqliteStorage;

use super::check_registry_file::check_registry_file;
use super::open_storage::open_storage;
use super::storage_slot::StorageSlot;
use super::Registry;
use crate::location::registry_file_path;
use crate::StoreError;

impl Registry {
    pub(super) fn with_storage<T>(
        &self, work: impl FnOnce(&SqliteStorage, &mut bool) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let mut slot = self.storage.lock().unwrap_or_else(|err| err.into_inner());
        let path = registry_file_path(&self.state_dir);
        if matches!(&*slot, StorageSlot::Replaced) {
            return Err(StoreError::RegistryReplaced { path });
        }
        let check = |slot: &mut StorageSlot| {
            check_registry_file(&path, &self.opened_file).inspect_err(|error| {
                if matches!(error, StoreError::RegistryReplaced { .. }) {
                    *slot = StorageSlot::Replaced;
                }
            })
        };
        check(&mut slot)?;
        if matches!(&*slot, StorageSlot::FailedCommit) {
            let reopened = open_storage(&self.state_dir, None);
            check(&mut slot)?;
            *slot = StorageSlot::Open(reopened?);
        }
        let StorageSlot::Open(storage) = &*slot else {
            return Err(StoreError::RegistryReplaced { path });
        };
        let mut failed_commit = false;
        let result = work(storage, &mut failed_commit);
        if failed_commit {
            *slot = StorageSlot::FailedCommit;
        }
        result
    }
}
