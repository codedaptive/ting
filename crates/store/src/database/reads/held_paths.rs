use std::collections::BTreeSet;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    pub fn held_paths(&self) -> Result<BTreeSet<String>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.held_paths();
        }
        Ok(self.all_files()?.into_iter().map(|file| file.path).collect())
    }
}
