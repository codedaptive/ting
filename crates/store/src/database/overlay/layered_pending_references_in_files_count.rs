use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(super) fn layered_pending_references_in_files_count(&self, files: &[String]) -> Result<usize, StoreError> {
        self.require_current_pin()?;
        if files.is_empty() {
            return Ok(0);
        }
        self.overlay.pending_references_in_files_count(files)
    }
}
