use crate::await_explicit_build::await_explicit_build;
use builder_ensure::close_held_root;
use builder_folder::{index_folder, release_writer_lock_in};
use builder_holds::{HoldKey, ServiceShared};
use host_lock_rebuild::REBUILD_LOCK_FILE;
use host_lock_writer::WRITER_LOCK_FILE;
use index_project::discard_project_index;
use index_types::IndexResult;
use shared_paths::canonical_path;
use std::path::Path;
use store_location::{database_path_in, is_initialized_in};
use watch_sync_errors::WatchSyncError;

/// Rebuilds the index of `root` (canonical) in the index folder `folder` (None: the default folder; its hold, lock
/// files, index and build are all that folder's) and answers the build's `IndexResult`, whether or not the build
/// succeeded. A root with no index is `Failed` ("<root> is not initialized"). The root is held and its index closed
/// in this builder (`close_held_root`, which leaves its key in `building` and `writer.pid` and `rebuild.pid` this
/// process's); a root that cannot be closed is `LockUnavailable` with why. The index is discarded under both pid
/// files (a warning is logged); a failed discard frees both, takes the key out of `building`, announces it and is
/// `Failed`. Then the build is an explicit one (`await_explicit_build`, its key already in `building`): `writer.pid`
/// stays this process's through the build and its `errors.log` step (skipped when `quiet`), and `rebuild.pid` is
/// handed over to the job, which takes it again on this process's own record, and the build's kept progress reports
/// are pushed to request `request` while it runs. No cold-build admission runs: the
/// builder takes any root it is asked for (spec rule 40), the server having refused an unsafe root before asking
/// unless `--force` overrode it (cli-index run_index.rs:35, as the fork does). The root is not held afterwards; the
/// next `ensure` holds it.
pub fn index_root(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
    quiet: bool,
    request: u64,
) -> Result<IndexResult, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    let folder = key.folder.as_deref();
    let data_folder = index_folder(folder);
    if !is_initialized_in(&root, data_folder.as_deref()) {
        return Err(WatchSyncError::Failed(format!("{} is not initialized", root.display())));
    }
    close_held_root(shared, &root, folder).map_err(WatchSyncError::LockUnavailable)?;
    match discard_project_index(&database_path_in(&root, data_folder.as_deref())) {
        Ok(Some(warning)) => shared.log(&format!("{}: {warning}", key.root)),
        Ok(None) => {}
        Err(e) => {
            release_writer_lock_in(&root, folder, REBUILD_LOCK_FILE);
            release_writer_lock_in(&root, folder, WRITER_LOCK_FILE);
            shared.lock().building.remove(&key);
            shared.notify();
            return Err(WatchSyncError::Failed(format!("could not discard the index of {}: {e}", key.root)));
        }
    }
    await_explicit_build(shared, &root, key, true, quiet, request)
}
