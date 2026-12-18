use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    pub fn own_metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.own_metadata(key);
        }
        self.metadata(key)
    }
}
