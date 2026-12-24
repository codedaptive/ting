use std::io;
use std::path::Path;

use super::hold_key::HoldKey;
use super::queue_place_of::queue_place_of;
use super::release_hold::release_hold;
use super::service_shared::ServiceShared;
use super::take_writer_in::take_writer_in;
use super::{QueuePlace, RemoveAnswer, REBUILD_IN_PROGRESS_MESSAGE};
use crate::folder::{index_folder, is_rebuild_in_progress_in, release_writer_lock_in};
use crate::registry::{registered_project_of, settle_project_if_unchanged, RecordSettlement, SettleOutcome};
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::shared::git::canonical_path;
use ::store::location::{index_dir_in, remove_ting_entries_in};
use ::watch_sync::WatchSyncError;

pub(super) fn remove_index_root(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
) -> Result<RemoveAnswer, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    let name = &key.root;
    let folder = key.folder.as_deref();
    if matches!(queue_place_of(shared, name, folder), QueuePlace::Queued { .. }) {
        return Err(WatchSyncError::NotHeld(format!("{name} is queued; the index builder does not hold it yet")));
    }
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
            Some(named) => remove_ting_entries_in(&root, Some(named)),
        };
        if existed {
            release_writer_lock_in(&root, folder, WRITER_LOCK_FILE);
        }
        removed.map_err(|e| WatchSyncError::Failed(format!("could not remove the index of {name}: {e}")))
    });
    shared.lock().building.remove(&key);
    shared.notify();
    removed.map(|kept| RemoveAnswer { removed: existed, kept })
}

fn remove(state_dir: &Path, root: &Path, data_folder: Option<&str>) -> io::Result<Vec<String>> {
    let mut kept = Vec::new();
    let settled = match registered_project_of(state_dir, root) {
        Some(rec) => settle_project_if_unchanged(state_dir, &rec, || {
            kept = remove_ting_entries_in(root, data_folder)?;
            Ok(RecordSettlement::Remove)
        })?,
        None => SettleOutcome::Gone,
    };
    if settled != SettleOutcome::Removed {
        return remove_ting_entries_in(root, data_folder);
    }
    Ok(kept)
}
