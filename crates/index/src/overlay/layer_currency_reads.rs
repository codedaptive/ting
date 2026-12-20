use ::store::{IndexCompletion, StoreError};

pub(crate) trait LayerCurrencyReads {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError>;
    fn own_metadata(&self, key: &str) -> Result<Option<String>, StoreError>;
    fn own_completion(&self) -> Result<IndexCompletion, StoreError>;
}
