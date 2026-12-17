use builder_folder::{index_folder, lock_path_in};
use host_lock_rebuild::REBUILD_LOCK_FILE;
use ccvcslib::SiblingWorkingCopy;
use repo_state_git::SiblingIndex;
use std::path::Path;
use store_location::{database_path_in, is_initialized_in};
use store_handle::Store;
use store_kit::StoreError;

/// True when the worktree has a database file (`has_database`), it holds an index schema (`initialized`), no
/// rebuild of it is running (`rebuild_held`), no `rebuild.pid` is in its data directory (`rebuild_pid_file`) and
/// its index is not an overlay (`overlay`): an overlay holds only the paths that differ from its base, so a copy of
/// it alone would miss paths (SPEC rule 11). The fork asks for `index_state = complete` instead (`4fdda779`,
/// `src/extensions/host/worktree-lifecycle/seed.ts`: 223-235, `hasCompleteIndex`). Tessera's cold build records
/// `index_state` (`index_repo`), but this check does not read it: a build in progress or killed mid-way is told apart
/// by its `rebuild.pid`.
pub fn is_seed_source(
    has_database: bool,
    initialized: bool,
    rebuild_held: bool,
    rebuild_pid_file: bool,
    overlay: bool,
) -> bool {
    has_database && initialized && !rebuild_held && !rebuild_pid_file && !overlay
}

/// Each of `entries` with its HEAD and whether its index in `folder` may be seeded from (`is_seed_source`: a
/// database file, an index schema, no rebuild held by `rebuild_held`, no `rebuild.pid` file in that folder, and a
/// database that is not an overlay, SPEC rule 11). The database is opened to ask for an overlay only when the other
/// four conditions admit it. A worktree indexed only under another folder name has no index here (SPEC rule 39).
/// `folder` None is the default folder (`index_folder`). The fork's `hasCompleteIndex` filter (seed.ts:223-235,
/// :368), with `is_seed_source`'s rule in place of `index_state = complete`.
pub fn sibling_indexes(
    entries: &[SiblingWorkingCopy],
    rebuild_held: &dyn Fn(&Path) -> bool,
    folder: Option<&str>,
) -> Vec<SiblingIndex> {
    let data_folder = index_folder(folder);
    let data_folder = data_folder.as_deref();
    entries
        .iter()
        .map(|entry| {
            let database = database_path_in(&entry.root, data_folder);
            let has_database = database.is_file();
            let initialized = is_initialized_in(&entry.root, data_folder);
            let held = rebuild_held(&entry.root);
            let rebuilding = lock_path_in(&entry.root, folder, REBUILD_LOCK_FILE).exists();
            SiblingIndex {
                worktree: entry.root.clone(),
                commit: entry.revision.clone(),
                indexed: is_seed_source(
                    has_database,
                    initialized,
                    held,
                    rebuilding,
                    has_database && initialized && !held && !rebuilding && is_overlay(&database),
                ),
            }
        })
        .collect()
}

/// True when the reader open of `database` refuses it as an overlay (`StoreError::OverlayNeedsBase`), at any
/// recorded schema version. Any other answer is false, the opened store dropped at once; a file with no recorded
/// version answers `StoreError::SchemaVersion` and is not an overlay here.
fn is_overlay(database: &Path) -> bool {
    matches!(Store::open_reader(database), Err(StoreError::OverlayNeedsBase { .. }))
}
