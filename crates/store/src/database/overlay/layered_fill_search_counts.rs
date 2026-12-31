use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub fn fill_search_counts(&self) -> Result<(), StoreError> {
        self.overlay.fill_search_counts()
    }
}
