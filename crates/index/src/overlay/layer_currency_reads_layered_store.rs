use super::layer_currency_reads::LayerCurrencyReads;
use ::store::{IndexCompletion, LayeredStore, StoreError, SyncReads};

impl LayerCurrencyReads for LayeredStore {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        SyncReads::metadata(self, key)
    }

    fn own_metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        LayeredStore::own_metadata(self, key)
    }

    fn own_completion(&self) -> Result<IndexCompletion, StoreError> {
        LayeredStore::own_completion(self)
    }
}
