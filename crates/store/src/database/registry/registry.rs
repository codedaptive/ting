use std::path::PathBuf;
use std::sync::Mutex;

use super::storage_slot::StorageSlot;

pub struct Registry {
    pub(super) storage: Mutex<StorageSlot>,
    pub(super) state_dir: PathBuf,
    pub(super) opened_file: std::fs::Metadata,
}
