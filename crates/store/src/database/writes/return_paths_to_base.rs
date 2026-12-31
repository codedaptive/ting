use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    pub fn return_paths_to_base(&self, paths: &[&str]) -> Result<(), StoreError> {
        match self.layer.as_deref() {
            Some(layer) => layer.return_paths_to_base(paths),
            None => Ok(()),
        }
    }
}
