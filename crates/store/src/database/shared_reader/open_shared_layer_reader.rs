use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use super::shared_key::{shared_key, SharedKey};
use super::shared_or_open::shared_or_open;
use super::shared_reader::SharedReader;
use crate::database::overlay::shadow_cache::ShadowCache;
use crate::{LayeredStore, OverlayBase, Store, StoreError};

pub fn open_shared_layer_reader(
    path: &Path,
    below: Arc<dyn OverlayBase>,
) -> Result<Arc<dyn OverlayBase>, StoreError> {
    static READERS: OnceLock<Mutex<HashMap<SharedKey, Weak<SharedReader>>>> = OnceLock::new();
    let registry = READERS.get_or_init(Mutex::default);
    Ok(shared_or_open(registry, shared_key(path, Some(&below))?, || {
        let cache = Arc::new(ShadowCache::new());
        SharedReader::open(|| {
            Ok(LayeredStore::new_sharing(
                Store::open_layer_reader(path, true)?,
                Arc::clone(&below),
                Arc::clone(&cache),
            ))
        })
    })?)
}
