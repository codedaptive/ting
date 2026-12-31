use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search_counts::search_counts_pending::search_counts_pending;

impl Store {
    pub fn supports_cold_resolved_write(&self) -> Result<bool, StoreError> {
        if !self.writable || self.layer.is_some() {
            return Ok(false);
        }
        search_counts_pending(self.rows().as_ref())
    }
}
