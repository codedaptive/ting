use ::shared::Language;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::CountReads;
use crate::database::counts::value_counts::value_counts;

impl Store {
    pub fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return CountReads::file_language_counts(layer);
        }
        value_counts(
            self.rows().as_ref(),
            "files",
            "language",
            Language::ALL,
            Language::as_str,
        )
    }
}
