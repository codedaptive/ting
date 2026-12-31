use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use super::shared_key::{shared_key, SharedKey};
use super::shared_or_open::shared_or_open;
use super::shared_reader::SharedReader;
use crate::{OverlayBase, Store, StoreError};

pub fn open_shared_base_reader(path: &Path) -> Result<Arc<dyn OverlayBase>, StoreError> {
    static READERS: OnceLock<Mutex<HashMap<SharedKey, Weak<SharedReader>>>> = OnceLock::new();
    let registry = READERS.get_or_init(Mutex::default);
    Ok(shared_or_open(registry, shared_key(path, None)?, || {
        SharedReader::open(|| Store::open_reader(path))
    })?)
}
