use std::path::Path;

use host_lock::writer::REBUILD_LOCK_FILE;
use repo_state::{GitWorktreeEntry, SiblingIndex};
use store::location::{database_path_in, is_initialized_in};
use store::{IndexCompletion, Store, StoreError};

use super::is_seed_source;
use crate::folder::{index_folder, lock_path_in};

pub fn sibling_indexes(
    entries: &[GitWorktreeEntry],
    rebuild_held: &dyn Fn(&Path) -> bool,
    folder: Option<&str>,
) -> Vec<SiblingIndex> {
    let data_folder = index_folder(folder);
    let data_folder = data_folder.as_deref();
    entries
        .iter()
        .map(|entry| {
            let database = database_path_in(&entry.path, data_folder);
            let has_database = database.is_file();
            let initialized = is_initialized_in(&entry.path, data_folder);
            let held = rebuild_held(&entry.path);
            let rebuilding = lock_path_in(&entry.path, folder, REBUILD_LOCK_FILE).exists();
            let (overlay, complete) = if has_database && initialized && !held && !rebuilding {
                match Store::open_reader(&database) {
                    Ok(store) => (false, matches!(store.own_completion(), Ok(IndexCompletion::Complete))),
                    Err(StoreError::OverlayNeedsBase { .. }) => (true, false),
                    Err(_) => (false, false),
                }
            } else {
                (false, false)
            };
            SiblingIndex {
                worktree: entry.path.clone(),
                commit: entry.head.clone(),
                indexed: is_seed_source(has_database, initialized, held, rebuilding, overlay, complete),
            }
        })
        .collect()
}
