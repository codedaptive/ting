use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    pub fn base_file_hash(&self, path: &str) -> Result<Option<String>, StoreError> {
        Ok(match &self.layer {
            Some(layer) => layer.base.file_by_path(path),
            None => self.file_by_path(path),
        }?
        .map(|record| record.content_hash))
    }
}
