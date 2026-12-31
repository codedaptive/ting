use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use super::shared_key::SharedKey;

pub(super) fn shared_or_open<T: ?Sized, E>(
    registry: &Mutex<HashMap<SharedKey, Weak<T>>>,
    key: SharedKey,
    open: impl FnOnce() -> Result<Arc<T>, E>,
) -> Result<Arc<T>, E> {
    let mut entries = registry.lock().unwrap_or_else(PoisonError::into_inner);
    entries.retain(|_, reader| reader.strong_count() > 0);
    if let Some(reader) = entries.get(&key).and_then(Weak::upgrade) {
        return Ok(reader);
    }
    let reader = open()?;
    entries.insert(key, Arc::downgrade(&reader));
    Ok(reader)
}
