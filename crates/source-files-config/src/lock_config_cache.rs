//! One lock serializes config stat/read/update, explicit clears and the writer's read/merge/write/invalidation.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex, MutexGuard};

use crate::cache_entry::CacheEntry;

static CACHE: LazyLock<Mutex<HashMap<PathBuf, CacheEntry>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub(super) fn lock_config_cache() -> MutexGuard<'static, HashMap<PathBuf, CacheEntry>> {
    // No user callback runs with this lock held; a poisoned lock still owns a usable map.
    CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
