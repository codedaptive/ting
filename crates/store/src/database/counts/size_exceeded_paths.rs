use super::file_class_paths::file_class_paths;
use super::size_exceeded_predicate::size_exceeded_predicate;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    pub fn size_exceeded_paths(&self) -> Result<Vec<String>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::size_exceeded_paths(layer);
        }
        let mut paths = file_class_paths(self, size_exceeded_predicate(), None)?;
        paths.dedup();
        Ok(paths)
    }
}
