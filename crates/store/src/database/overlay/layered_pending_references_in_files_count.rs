use super::layered_reference_reads::visible_base_pending;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::PENDING_COUNT_PAGE;

impl LayeredStore {
    pub(super) fn layered_pending_references_in_files_count(&self, files: &[String]) -> Result<usize, StoreError> {
        self.require_current_pin()?;
        if files.is_empty() {
            return Ok(0);
        }
        let shadow = self.shadowed_reads()?;
        let mut cursor = 0;
        let mut count = 0;
        loop {
            let (visible, scanned) = visible_base_pending(
                &shadow,
                &|after, limit| self.base.pending_references_in_files_after(files, after, limit, None),
                cursor,
                PENDING_COUNT_PAGE,
            )?;
            count += visible.len();
            let Some(last) = scanned else { break };
            cursor = last;
        }
        Ok(count + self.overlay.pending_references_in_files_count(files)?)
    }
}
