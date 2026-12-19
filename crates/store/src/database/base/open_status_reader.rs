use std::path::Path;

use super::{Store, StoreError};

impl Store {
    pub fn open_status_reader(path: &Path) -> Result<Store, StoreError> {
        Store::open_status_layer(path, false)
    }
}
