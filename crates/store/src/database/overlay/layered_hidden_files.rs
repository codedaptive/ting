use ::shared::FileRecord;

use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in crate::database) fn hidden_files(&self, shadow: &ShadowedReads) -> Result<Vec<FileRecord>, StoreError> {
        let mut files = Vec::with_capacity(shadow.paths.len());
        for path in &shadow.paths {
            files.extend(self.base.file_by_path(path)?);
        }
        Ok(files)
    }
}
