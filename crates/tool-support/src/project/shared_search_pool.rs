use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

use ::search::search::corpus::SearchReader;

pub(super) type SearchPool = Arc<Mutex<Vec<SearchReader>>>;
type Registry = HashMap<PathBuf, Weak<Mutex<Vec<SearchReader>>>>;

static POOLS: OnceLock<Mutex<Registry>> = OnceLock::new();

pub(super) fn shared_search_pool(search_path: &Path) -> SearchPool {
    let mut pools = POOLS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    pools.retain(|_, pool| pool.strong_count() > 0);
    if let Some(pool) = pools.get(search_path).and_then(Weak::upgrade) {
        return pool;
    }
    let pool = SearchPool::default();
    pools.insert(search_path.to_path_buf(), Arc::downgrade(&pool));
    pool
}
