use std::sync::{Mutex, MutexGuard};

static CACHE_LOCK: Mutex<()> = Mutex::new(());

pub fn cache_lock() -> MutexGuard<'static, ()> {
    CACHE_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
