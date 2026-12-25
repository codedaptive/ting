use std::path::Path;

use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::queue_open::queue_open;
use super::queued_place_of::queued_place_of;
use super::remove_claimed_index::{remove_claimed_index, UNINIT_MODE};
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::{QueuePlace, RemoveAnswer, REBUILD_IN_PROGRESS_MESSAGE};
use crate::folder::{
    index_folder, is_rebuild_in_progress_in, live_holders, read_writer_lock_in, release_writer_lock_in, TingRemoval,
};
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::shared::git::canonical_path;
use ::store::location::{database_path_in, index_dir_in, KeptReason};
use ::watch_sync::WatchSyncError;

pub(super) fn remove_index_root(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
) -> Result<RemoveAnswer, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    let data_folder = index_folder(key.folder.as_deref());
    if matches!(queued_place_of(shared, &key), Some(QueuePlace::Queued { .. })) {
        return Err(WatchSyncError::NotHeld(format!("{} is queued; the index builder does not hold it yet", key.root)));
    }
    let found = std::fs::symlink_metadata(index_dir_in(&root, data_folder.as_deref())).ok().map(|m| m.file_type());
    claim(&mut shared.lock(), &key, &root, found.is_some_and(|kind| kind.is_symlink()))?;
    shared.notify();
    let removed = remove_claimed_index(shared, &key, &root, data_folder.as_deref(), found);
    let queued = end_claim(&mut shared.lock(), &key, removed.is_ok());
    shared.notify();
    if let Err(error) = queued {
        shared.log(&format!("could not queue the open of {}: {error}", key.root));
    }
    removed.map(|removal| answer(found.is_some(), removal))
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

fn claim(state: &mut ServiceState, key: &HoldKey, root: &Path, linked: bool) -> Result<(), WatchSyncError> {
    if state.building.contains(key) {
        return Err(WatchSyncError::LockUnavailable(format!("a build of {} is under way", key.root)));
    }
    if !linked && is_rebuild_in_progress_in(root, key.folder.as_deref()) {
        return Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into()));
    }
    state.building.insert(key.clone());
    state.removing.insert(key.clone());
    Ok(())
}

fn end_claim(state: &mut ServiceState, key: &HoldKey, removed: bool) -> Result<(), String> {
    state.building.remove(key);
    state.removing.remove(key);
    let owed = state.layer_builds_owed.contains(key) && !state.stopping && !state.holds.contains_key(key);
    if removed || owed {
        state.layer_builds_owed.remove(key);
    }
    if removed {
        return Ok(());
    }
    let retaken = if owed { queue_open(state, key).map(|_| ()) } else { Ok(()) };
    let hold_stands = state
        .holds
        .get(key)
        .is_some_and(|hold| !hold.closed && matches!(hold.phase, HoldPhase::Held | HoldPhase::Opening));
    let (root, folder) = (Path::new(&key.root), key.folder.as_deref());
    let taken_by_uninit =
        || read_writer_lock_in(root, folder, WRITER_LOCK_FILE).is_some_and(|writer| writer.mode == UNINIT_MODE);
    let in_use = || !live_holders(&database_path_in(root, index_folder(folder).as_deref())).is_empty();
    if !hold_stands && (taken_by_uninit() || !in_use()) {
        release_writer_lock_in(root, folder, WRITER_LOCK_FILE);
    }
    retaken
}
