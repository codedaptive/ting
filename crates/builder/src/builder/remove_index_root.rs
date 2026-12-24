use std::path::Path;

use super::hold_key::HoldKey;
use super::queue_open::queue_open;
use super::queue_place_of::queue_place_of;
use super::remove_claimed_index::remove_claimed_index;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::{QueuePlace, RemoveAnswer, REBUILD_IN_PROGRESS_MESSAGE};
use crate::folder::{index_folder, is_rebuild_in_progress_in, TingRemoval};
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
    let data_folder = index_folder(key.folder.as_deref());
    let dir = index_dir_in(&root, data_folder.as_deref());
    let found = std::fs::symlink_metadata(&dir);
    if found.as_ref().is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        let name = dir.file_name().unwrap_or(dir.as_os_str()).to_string_lossy().into_owned();
        return Ok(answer(false, TingRemoval { kept: vec![(name, KeptReason::Link)], unlinked: Vec::new() }));
    }
    if matches!(queue_place_of(shared, &key.root, key.folder.as_deref()), QueuePlace::Queued { .. }) {
        return Err(WatchSyncError::NotHeld(format!("{} is queued; the index builder does not hold it yet", key.root)));
    }
    claim(&mut shared.lock(), &key, &root)?;
    shared.notify();
    let removed = remove_claimed_index(shared, &key, &root, data_folder.as_deref(), found.is_ok());
    let queued = end_claim(&mut shared.lock(), &key, removed.is_ok());
    shared.notify();
    if let Err(error) = queued {
        shared.log(&format!("could not queue the open of {}: {error}", key.root));
    }
    removed.map(|removal| answer(found.is_ok(), removal))
}

fn answer(removed: bool, removal: TingRemoval) -> RemoveAnswer {
    RemoveAnswer {
        removed,
        kept: removal.kept.iter().map(|(name, _)| name.clone()).collect(),
        kept_reasons: removal.kept.into_iter().map(|(name, reason)| (name, reason_word(reason).to_string())).collect(),
        unlinked: removal.unlinked,
    }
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

fn claim(state: &mut ServiceState, key: &HoldKey, root: &Path) -> Result<(), WatchSyncError> {
    if state.building.contains(key) {
        return Err(WatchSyncError::LockUnavailable(format!("a build of {} is under way", key.root)));
    }
    if is_rebuild_in_progress_in(root, key.folder.as_deref()) {
        return Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into()));
    }
    state.building.insert(key.clone());
    state.removing.insert(key.clone());
    Ok(())
}

fn end_claim(state: &mut ServiceState, key: &HoldKey, removed: bool) -> Result<(), String> {
    state.building.remove(key);
    state.removing.remove(key);
    if removed {
        state.layer_builds_owed.remove(key);
    } else if !state.stopping && !state.holds.contains_key(key) && state.layer_builds_owed.remove(key) {
        queue_open(state, key)?;
    }
    Ok(())
}
