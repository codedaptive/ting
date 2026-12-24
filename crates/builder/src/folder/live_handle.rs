use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use ::shared::git::canonical_path;

static LIVE: Mutex<Vec<Arc<OpenIndex>>> = Mutex::new(Vec::new());

pub(super) struct OpenIndex {
    pub(super) database: PathBuf,
    pub(super) linked: Option<PathBuf>,
    pub(super) holder: &'static str,
}

pub(crate) struct LiveHandle(Arc<OpenIndex>);

impl LiveHandle {
    pub(crate) fn open(database: &Path, holder: &'static str) -> LiveHandle {
        let entry = Arc::new(OpenIndex {
            database: canonical_path(database),
            linked: link_path(database),
            holder,
        });
        live().push(Arc::clone(&entry));
        LiveHandle(entry)
    }
}

impl Drop for LiveHandle {
    fn drop(&mut self) {
        live().retain(|entry| !Arc::ptr_eq(entry, &self.0));
    }
}

fn link_path(database: &Path) -> Option<PathBuf> {
    let folder = database.parent()?;
    if !folder.is_symlink() {
        return None;
    }
    Some(canonical_path(folder.parent()?).join(folder.file_name()?).join(database.file_name()?))
}

pub(super) fn live() -> MutexGuard<'static, Vec<Arc<OpenIndex>>> {
    LIVE.lock().unwrap_or_else(|e| e.into_inner())
}
