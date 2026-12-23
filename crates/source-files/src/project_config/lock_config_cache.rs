use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex, MutexGuard};

use super::cache_entry::CacheEntry;

static CACHE: LazyLock<Mutex<HashMap<PathBuf, CacheEntry>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub(super) fn lock_config_cache() -> MutexGuard<'static, HashMap<PathBuf, CacheEntry>> {
    CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
