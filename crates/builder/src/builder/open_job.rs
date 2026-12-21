use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;

use super::begin_open::begin_open;
use super::early_watch::EarlyWatch;
use super::install::install;
use super::open_catch_up_owed::open_catch_up_owed;
use super::replace_index::replace_index;
use super::prior_build::prior_build;
use super::discard_marked::discard_marked;
use super::fail_if_gone::fail_if_gone;
use super::fail_open::fail_open;
use super::fail_open_in::fail_open_in;
use super::gone_below::gone_below;
use super::request_layer_build::request_layer_build;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::layer_catch_up::layer_catch_up;
use super::layer_finished::layer_finished;
use super::layer_wait::LayerWait;
use super::open_index_writer::open_index_writer;
use super::service_shared::ServiceShared;
use crate::folder::{index_folder, is_rebuild_in_progress_in, release_writer_lock_in, try_acquire_writer_lock_in};
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path_in;
use ::watch_sync::classify_store_error;
use crate::folder::is_absent;
use crate::registry::{drop_marker, project_layer_of, ProjectKind};
use ::watch_sync::WatchSyncError;

pub(super) fn open_job(
    shared: &Arc<ServiceShared>,
    root: &str,
    folder: Option<&str>,
    cancel: Option<&AtomicBool>,
    deadline_ms: Option<u64>,
) -> Result<(), WatchSyncError> {
    let path = Path::new(root);
    let key = HoldKey::of(path, folder);
    let folder = key.folder.as_deref();
    let db_path = database_path_in(path, index_folder(folder).as_deref());
    let dir = &shared.options.state_dir;
    let layer = project_layer_of(dir, path);
    if layer.as_ref().is_some_and(|layer| layer.kind == ProjectKind::Index)
        && std::fs::read_to_string(drop_marker(dir, path)).ok().as_deref() == Some(folder.unwrap_or_default())
    {
        if is_absent(path) {
            return Err(WatchSyncError::Failed(format!("{root} is gone")));
        }
        return replace_index(shared, &key);
    }
    let layer = layer.filter(|layer| layer.kind == ProjectKind::Overlay);
    let overlay = layer.is_some();
    if let Some(gone) = layer.as_ref().and_then(|_| gone_below(dir, path)) {
        let message = format!("{gone} is gone");
        let mut state = shared.lock();
        let generation = state.holds.get(&key).map(|hold| hold.generation);
        fail_open_in(&mut state, &key, generation, true, &message);
        drop(state);
        shared.notify();
        shared.log(&format!("Could not hold {}: {message}", key.root));
        return Err(WatchSyncError::Failed(message));
    }
    let Some(generation) = begin_open(shared, &key, overlay) else { return Ok(()) };
    shared.lock().base_moving.remove(&key);
    fail_if_gone(shared, &key, generation, overlay, root)?;
    let waiting = || layer.as_ref().is_some_and(|layer| {
        super::unfinished_base::unfinished_base(dir, &(layer.base.clone(), key.folder.clone())).is_some()
    });
    let defer = || {
        let mut state = shared.lock();
        if state.holds.get(&key).is_none_or(|hold| hold.generation == generation) {
            request_layer_build(&mut state, &key).map_err(WatchSyncError::Failed)?;
            shared.notify();
        }
        Ok(())
    };
    if waiting() {
        return defer();
    }
    let fail = |message| {
        if shared.lock().base_moving.contains(&key) || waiting() {
            defer()
        } else {
            fail_open(shared, &key, generation, overlay, message)
        }
    };
    if !overlay && !db_path.is_file() {
        return fail(format!("{root} has no index"));
    }
    let writer = if (overlay && prior_build(shared, &key)) || is_rebuild_in_progress_in(path, folder) {
        Ok(None)
    } else {
        try_acquire_writer_lock_in(path, folder, "builder", WRITER_LOCK_FILE).map(Some)
    };
    let message = match writer {
        Err(e) => return fail(format!("could not take the writer lock of {root}: {e}")),
        Ok(Some(WriterAcquire::Taken { existing, pid_path })) => {
            Some(LayerWait::WriterLock(existing.as_ref(), &pid_path).message(&key.root))
        }
        Ok(None) if is_rebuild_in_progress_in(path, folder) => Some(LayerWait::Rebuild.message(&key.root)),
        Ok(None) => Some(LayerWait::PriorBuild.message(&key.root)),
        Ok(Some(WriterAcquire::Acquired { .. })) => None,
    };
    if let Some(message) = message {
        hold_foreign(shared, &key, generation, overlay && !layer_finished(dir, path, folder), message);
        return Ok(());
    }
    let early = EarlyWatch::start(shared, &key, generation);
    let opened = match &layer {
        Some(layer) => discard_marked(&shared.options.state_dir, path, folder)
            .map_err(|error| WatchSyncError::Failed(error.to_string()))
            .and_then(|()| layer_catch_up(shared, path, folder, layer, false, cancel, deadline_ms)),
        None => open_index_writer(&db_path, shared.options.timing.store_busy_timeout)
            .map(|store| (store, None))
            .map_err(|e| classify_store_error(&e)),
    };
    if overlay && ::shared::stop_requested(cancel) {
        drop(opened);
        early.stop(shared);
        release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
        return fail(format!("open of {root} stopped at its deadline; the next open resumes the layer"));
    }
    let (store, owed) = match opened {
        Ok((store, synced)) => {
            let owed = open_catch_up_owed(synced.as_ref(), synced.as_ref().and_then(|_| store.completion().ok()));
            (Arc::new(store), owed)
        }
        Err(error) => {
            early.stop(shared);
            release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
            return fail(error.message().to_string());
        }
    };
    install(shared, &key, generation, store, owed, early);
    Ok(())
}

fn hold_foreign(shared: &ServiceShared, key: &HoldKey, generation: u64, owes_build: bool, message: String) {
    let next_try = Instant::now() + shared.options.timing.own_retry;
    let mut state = shared.lock();
    if let Some(hold) = state.hold_mut(key, generation) {
        hold.phase = HoldPhase::Foreign { next_try };
        hold.waits_for = Some(if hold.closed {
            LayerWait::Closing.message(&key.root)
        } else {
            message
        });
        hold.caught_up = true;
        if owes_build {
            state.layer_builds_owed.insert(key.clone());
        }
    }
    drop(state);
    shared.notify();
}
