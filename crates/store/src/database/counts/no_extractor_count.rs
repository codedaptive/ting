use super::file_class_count::file_class_count;
use super::no_extractor_predicate::no_extractor_predicate;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    pub fn no_extractor_count(&self) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::no_extractor_count(layer);
        }
        file_class_count(self, no_extractor_predicate(), None)
    }
}
