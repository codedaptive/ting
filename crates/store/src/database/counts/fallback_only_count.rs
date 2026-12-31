use super::fallback_only_predicate::fallback_only_predicate;
use super::file_class_count::file_class_count;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    pub fn fallback_only_count(&self) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::fallback_only_count(layer);
        }
        file_class_count(self, fallback_only_predicate(), None)
    }
}
