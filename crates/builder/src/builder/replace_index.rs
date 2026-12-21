use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::prior_build::prior_build;
use crate::folder::release_writer_lock_in;
use super::close_held_root::take_locks;
use super::discard_marked::discard_marked;
use super::retire::retire;
use super::queue_open::queue_open;
use super::rehold_root::rehold_root;
use super::request_layer_build::request_layer_build;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use ::host_lock::writer::WRITER_LOCK_FILE;
use crate::folder::is_absent;
use crate::JobKind;
use ::watch_sync::WatchSyncError;

pub(super) fn replace_index(
    shared: &ServiceShared,
    key: &HoldKey,
    cancel: Option<&AtomicBool>,
) -> Result<(), WatchSyncError> {
    let path = Path::new(&key.root);
    let folder = key.folder.as_deref();
    let waited = prior_build(shared, key, cancel);
    if ::shared::stop_requested(cancel) {
        return Ok(());
    }
    if waited {
        request_layer_build(&mut shared.lock(), key).map_err(WatchSyncError::Failed)?;
        shared.notify();
        return Ok(());
    }
    let mut state = shared.lock();
    if let Some(hold) = state.holds.get_mut(key).filter(|hold| hold.closed) {
        hold.waits_for = Some(super::layer_wait::LayerWait::Closing.message(&key.root));
        state.layer_builds_owed.insert(key.clone());
        return Ok(());
    }
    if state.queue.find_waiting(|job| {
        job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
    }).is_some() {
        return Ok(());
    }
    if !take_locks(path, folder, false) {
        if is_absent(path) {
            return Err(WatchSyncError::Failed(format!("{} is gone", key.root)));
        }
        return Err(WatchSyncError::LockUnavailable(format!("the index of {} is in use", key.root)));
    }
    state.layer_builds_owed.remove(key);
    let retired = state.holds.remove(key);
    state.building.insert(key.clone());
    drop(state);
    shared.notify();
    let closed = retired.is_none_or(|old| retire(shared, key, old));
    let result = if closed {
        discard_marked(&shared.options.state_dir, path, folder)
    } else {
        Err(std::io::Error::other(format!("the index of {} is still open", key.root)))
    };
    if let Err(error) = result {
        release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
        release_writer_lock_in(path, folder, ::host_lock::writer::REBUILD_LOCK_FILE);
        shared.lock().building.remove(key);
        shared.notify();
        return Err(WatchSyncError::Failed(error.to_string()));
    }
    rehold_root(shared, path, folder);
    let mut state = shared.lock();
    if state.building.contains(key) {
        queue_open(&mut state, key).map_err(WatchSyncError::Failed)?;
        shared.notify();
    }
    Ok(())
}
