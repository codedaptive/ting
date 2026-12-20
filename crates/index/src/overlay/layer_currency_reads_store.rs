use super::layer_currency_reads::LayerCurrencyReads;
use ::store::{IndexCompletion, Store, StoreError};

impl LayerCurrencyReads for Store {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        Store::metadata(self, key)
    }

    fn own_metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        Store::own_metadata(self, key)
    }

    fn own_completion(&self) -> Result<IndexCompletion, StoreError> {
        Store::own_completion(self)
    }
}
