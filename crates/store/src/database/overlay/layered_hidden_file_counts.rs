use ::shared::Language;

use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in crate::database) fn hidden_file_counts(
        &self,
        shadow: &ShadowedReads,
    ) -> Result<Vec<(Language, usize)>, StoreError> {
        let paths: Vec<_> = shadow.paths.iter().map(String::as_str).collect();
        self.base.file_language_counts_at(&paths)
    }
}
