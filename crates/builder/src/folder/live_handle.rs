use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use ::shared::git::{canonical_path, resolve_path};

static LIVE: Mutex<Vec<Arc<OpenIndex>>> = Mutex::new(Vec::new());

struct OpenIndex {
    database: PathBuf,
    linked: Option<PathBuf>,
    holder: &'static str,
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

pub(crate) fn live_holders(database: &Path) -> Vec<&'static str> {
    let resolved = linked_database(database).unwrap_or_else(|| canonical_path(database));
    live()
        .iter()
        .filter(|entry| {
            entry.database == resolved || entry.database == database || entry.linked.as_deref() == Some(database)
        })
        .map(|entry| entry.holder)
        .collect()
}

fn link_path(database: &Path) -> Option<PathBuf> {
    let folder = database.parent()?;
    if !folder.is_symlink() {
        return None;
    }
    Some(canonical_path(folder.parent()?).join(folder.file_name()?).join(database.file_name()?))
}

fn linked_database(database: &Path) -> Option<PathBuf> {
    let folder = database.parent()?;
    let target = std::fs::read_link(folder).ok()?;
    Some(resolve_path(folder.parent()?, &target).join(database.file_name()?))
}

fn live() -> MutexGuard<'static, Vec<Arc<OpenIndex>>> {
    LIVE.lock().unwrap_or_else(|e| e.into_inner())
}
