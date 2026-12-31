use super::checkpoint::checkpoint;
use super::sync_files::sync_files;
use crate::database::base::sync_folder::sync_folder;
use crate::{LayeredStore, StoreError};

impl LayeredStore {
    pub fn seal_generation_file(&self) -> Result<(), StoreError> {
        checkpoint(&self.overlay)?;
        sync_files(self.overlay.path())?;
        sync_folder(self.overlay.path())
    }
}
