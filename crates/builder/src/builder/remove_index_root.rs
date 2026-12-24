use std::io;
use std::path::Path;

use super::hold_key::HoldKey;
use super::queue_place_of::queue_place_of;
use super::release_hold::release_hold;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::take_writer_in::take_writer_in;
use super::{QueuePlace, RemoveAnswer, REBUILD_IN_PROGRESS_MESSAGE};
use crate::folder::{
    index_folder, is_rebuild_in_progress_in, lock_path_in, release_writer_lock_in, remove_ting_entries_in, TingRemoval,
};
use crate::registry::{registered_project_of, settle_project_if_unchanged, RecordSettlement, SettleOutcome};
use ::host_lock::writer::{writer_lock_held_message, WriterLockInfo, WRITER_LOCK_FILE};
use ::shared::git::canonical_path;
use ::store::location::{index_dir_in, KeptReason};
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
        release_hold(shared, &key, !existed);
        let refusal = open_index_refusal(&shared.lock(), &key, &root);
        let failed = |e: String| WatchSyncError::Failed(format!("could not remove the index of {name}: {e}"));
        let removed = match (refusal, folder) {
            (Some(refusal), _) => Err(refusal),
            (None, None) => {
                remove(&shared.options.state_dir, &root, data_folder.as_deref()).map_err(|e| failed(e.to_string()))
            }
            (None, Some(named)) => remove_ting_entries_in(&root, Some(named)).map_err(|e| failed(e.to_string())),
        };
        if existed && !shared.lock().holds.contains_key(&key) {
            release_writer_lock_in(&root, folder, WRITER_LOCK_FILE);
        }
        let removal = removed?;
        if removal.kept.is_empty() {
            let dir = index_dir_in(&root, data_folder.as_deref());
            remove_empty_folder(&dir).map_err(|e| failed(format!("{}: {e}", dir.display())))?;
        }
        Ok(removal)
    });
    shared.lock().building.remove(&key);
    shared.notify();
    removed.map(|removal| RemoveAnswer {
        removed: existed,
        kept: removal.kept.iter().map(|(name, _)| name.clone()).collect(),
        kept_reasons: removal.kept.into_iter().map(|(name, reason)| (name, reason_word(reason).to_string())).collect(),
        unlinked: removal.unlinked,
    })
}

fn reason_word(reason: KeptReason) -> &'static str {
    match reason {
        KeptReason::Foreign => "foreign",
        KeptReason::EditedGitignore => "editedGitignore",
        KeptReason::Link => "link",
        KeptReason::Lock => "lock",
        KeptReason::KeyHeld => "keyHeld",
    }
}

fn open_index_refusal(state: &ServiceState, key: &HoldKey, root: &Path) -> Option<WatchSyncError> {
    if state.stopping {
        return Some(WatchSyncError::Failed("the index builder is stopping".into()));
    }
    let info = WriterLockInfo::stamped(root, &state.store_users.get(key)?.join(", "), 0);
    let pid_path = lock_path_in(root, key.folder.as_deref(), WRITER_LOCK_FILE);
    Some(WatchSyncError::LockUnavailable(writer_lock_held_message(Some(&info), &pid_path)))
}

fn remove_empty_folder(dir: &Path) -> io::Result<()> {
    match std::fs::remove_dir(dir) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

fn remove(state_dir: &Path, root: &Path, data_folder: Option<&str>) -> io::Result<TingRemoval> {
    let mut removal = TingRemoval::default();
    let settled = match registered_project_of(state_dir, root) {
        Some(rec) => settle_project_if_unchanged(state_dir, &rec, || {
            removal = remove_ting_entries_in(root, data_folder)?;
            Ok(RecordSettlement::Remove)
        })?,
        None => SettleOutcome::Gone,
    };
    if settled != SettleOutcome::Removed {
        return remove_ting_entries_in(root, data_folder);
    }
    Ok(removal)
}
