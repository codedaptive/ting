use super::missing_symbols_count::missing_symbols_count;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    pub fn failed_parse_count(&self) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::failed_parse_count(layer);
        }
        missing_symbols_count(self, None)
    }
}
