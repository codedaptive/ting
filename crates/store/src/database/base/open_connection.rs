use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

pub(in crate::database) struct OpenConnection {
    pub(super) path: PathBuf,
}

pub(super) fn counts() -> MutexGuard<'static, HashMap<PathBuf, usize>> {
    static COUNTS: OnceLock<Mutex<HashMap<PathBuf, usize>>> = OnceLock::new();
    COUNTS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

impl OpenConnection {
    pub(in crate::database) fn count(path: &Path) -> Arc<OpenConnection> {
        let path = path.to_path_buf();
        *counts().entry(path.clone()).or_default() += 1;
        Arc::new(Self { path })
    }
}
