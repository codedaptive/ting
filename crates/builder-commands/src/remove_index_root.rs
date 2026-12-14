use crate::claim::take_writer_in;
use builder_folder::{index_folder, is_rebuild_in_progress_in, release_writer_lock_in};
use builder_holds::{release_hold, HoldKey, ServiceShared};
use builder_protocol::REBUILD_IN_PROGRESS_MESSAGE;
use builder_registry::{registered_project_of, settle_project_if_unchanged, RecordSettlement, SettleOutcome};
use host_lock::writer::WRITER_LOCK_FILE;
use shared_paths::canonical_path;
use std::io;
use std::path::Path;
use store_location::{index_dir_in, remove_directory_in};
use watch_sync_errors::WatchSyncError;

/// Lets go of `root`'s (canonical) index in `folder` (None: the default folder) and deletes that data folder,
/// answering whether there was one (an entry in its place counts, measured before anything is taken); the root's
/// indexes in other folders, and their holds, are left as they are, and so is its registry record for a named folder:
/// that record serves every folder of the root, so the default folder's registration (and its layer) outlives a named
/// folder's removal. The user asked, so there is no liveness judgement (unlike `registry::tear_down_root`, which keeps
/// a live root). Under one service lock: a root whose build is under way here (`building`) is `LockUnavailable`
/// ("a build of <root> is under way"), one another process's rebuild holds (`rebuild.pid`) is `LockUnavailable` with
/// `REBUILD_IN_PROGRESS_MESSAGE`, and otherwise its key is put in `building` for the removal, so no `ensure` holds
/// it meanwhile, and taken out (and announced) at the end whatever happens. When the data folder exists, its
/// `writer.pid` is taken in mode `uninit` (`take_writer_in`; this process's own hold's record counts as taken) before
/// anything is let go: another live process's is `LockUnavailable` with host_lock's held-writer message and an error
/// is `Failed`, both with nothing deleted. The hold is then released keeping that `writer.pid` (`release_hold`), the
/// folder deleted, and `writer.pid` freed after (when the deletion left it). With no data folder nothing is taken and
/// the release frees the hold's `writer.pid`. An index still open elsewhere is logged and the removal goes on. In the
/// default folder, a registered root's folder is deleted under its record lock and its record removed with it
/// (`settle_project_if_unchanged`), as the teardown does; a record changed meanwhile is kept and the folder deleted
/// anyway. A deletion error is `Failed` ("could not remove the index of <root>: <error>").
pub fn remove_index_root(shared: &ServiceShared, root: &str, folder: Option<&str>) -> Result<bool, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    let name = &key.root;
    let folder = key.folder.as_deref();
    let data_folder = index_folder(folder);
    let existed = std::fs::symlink_metadata(index_dir_in(&root, data_folder.as_deref())).is_ok();
    {
        let mut state = shared.lock();
        if state.building.contains(&key) {
            return Err(WatchSyncError::LockUnavailable(format!("a build of {name} is under way")));
        }
        if is_rebuild_in_progress_in(&root, folder) {
            return Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into()));
        }
        state.building.insert(key.clone());
    }
    shared.notify();
    let taken = if existed { take_writer_in(&root, folder, "uninit") } else { Ok(()) };
    let removed = taken.and_then(|()| {
        if !release_hold(shared, &key, !existed) {
            shared.log(&format!("the index of {name} is still open elsewhere; removing it anyway"));
        }
        let removed = match folder {
            None => remove(&shared.options.state_dir, &root, data_folder.as_deref()),
            Some(named) => remove_directory_in(&root, Some(named)),
        };
        if existed {
            release_writer_lock_in(&root, folder, WRITER_LOCK_FILE);
        }
        removed.map_err(|e| WatchSyncError::Failed(format!("could not remove the index of {name}: {e}")))
    });
    shared.lock().building.remove(&key);
    shared.notify();
    removed.map(|()| existed)
}

/// Deletes the default data folder `data_folder` of `root`, and its record under the record lock when it is
/// registered.
fn remove(state_dir: &Path, root: &Path, data_folder: Option<&str>) -> io::Result<()> {
    let settled = match registered_project_of(state_dir, root) {
        Some(rec) => settle_project_if_unchanged(state_dir, &rec, || {
            remove_directory_in(root, data_folder)?;
            Ok(RecordSettlement::Remove)
        })?,
        None => SettleOutcome::Gone,
    };
    if settled != SettleOutcome::Removed {
        remove_directory_in(root, data_folder)?;
    }
    Ok(())
}
