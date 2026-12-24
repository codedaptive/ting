use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use ::shared::git::canonical_path;

static LIVE: Mutex<Vec<(PathBuf, &'static str)>> = Mutex::new(Vec::new());

pub(crate) struct LiveHandle {
    database: PathBuf,
    holder: &'static str,
}

impl LiveHandle {
    pub(crate) fn open(database: &Path, holder: &'static str) -> LiveHandle {
        let database = canonical_path(database);
        live().push((database.clone(), holder));
        LiveHandle { database, holder }
    }
}

impl Drop for LiveHandle {
    fn drop(&mut self) {
        let mut live = live();
        if let Some(at) = live.iter().position(|(database, holder)| *database == self.database && *holder == self.holder) {
            live.remove(at);
        }
    }
}

pub(crate) fn live_holders(database: &Path) -> Vec<&'static str> {
    let database = canonical_path(database);
    live().iter().filter(|(open, _)| *open == database).map(|(_, holder)| *holder).collect()
}

fn live() -> MutexGuard<'static, Vec<(PathBuf, &'static str)>> {
    LIVE.lock().unwrap_or_else(|e| e.into_inner())
}
