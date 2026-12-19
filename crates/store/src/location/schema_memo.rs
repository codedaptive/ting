use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::SystemTime;

type FileStamp = (SystemTime, u64);
pub(super) type MemoKey = (FileStamp, Option<FileStamp>);
type Cache = HashMap<PathBuf, (MemoKey, bool)>;

pub(super) fn memoized(path: &Path, key: MemoKey, inspect: impl FnOnce() -> bool) -> bool {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let cache = CACHE.get_or_init(Mutex::default);
    let lock = || cache.lock().unwrap_or_else(|poison| poison.into_inner());
    if let Some(&(cached, initialized)) = lock().get(path) {
        if cached == key {
            return initialized;
        }
    }
    let initialized = inspect();
    lock().insert(path.to_path_buf(), (key, initialized));
    initialized
}
