use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use super::begin_open::begin_open;
use super::clear_layer_failure::clear_layer_failure;
use super::early_watch::EarlyWatch;
use super::end_job_clock::end_job_clock;
use super::install::install;
use super::open_catch_up_owed::open_catch_up_owed;
use super::prior_build::prior_build;
use super::fail_if_gone::fail_if_gone;
use super::fail_open::fail_open;
use super::request_layer_build::request_layer_build;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::layer_catch_up::layer_catch_up;
use super::open_index_writer::open_index_writer;
use super::lineage_refusal::lineage_refusal;
use super::service_shared::ServiceShared;
use crate::folder::{index_folder, is_rebuild_in_progress_in, release_writer_lock_in, try_acquire_writer_lock_in};
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path_in;
use ::watch_sync::classify_store_error;
use crate::registry::{project_layer_of, ProjectKind};
use ::watch_sync::WatchSyncError;

pub(super) fn open_job(
    shared: &Arc<ServiceShared>,
    id: &str,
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
    let layer = layer.filter(|layer| layer.kind == ProjectKind::Overlay);
    let overlay = layer.is_some();
    let end = || end_job_clock(&mut shared.lock(), id);
    let Some(generation) = begin_open(shared, &key, overlay) else {
        end();
        return Ok(());
    };
    shared.lock().base_moving.remove(&key);
    fail_if_gone(shared, &key, generation, overlay, root).inspect_err(|_| end())?;
    if let Some(over) = lineage_refusal(path) {
        end();
        return fail_open(shared, &key, generation, overlay, over.message());
    }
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
        end();
        return defer();
    }
    let deferred = || shared.lock().base_moving.contains(&key) || waiting();
    let fail = |message| {
        end();
        if deferred() {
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
    match writer {
        Err(e) => return fail(format!("could not take the writer lock of {root}: {e}")),
        Ok(None | Some(WriterAcquire::Taken { .. })) => {
            let next_try = Instant::now() + shared.options.timing.own_retry;
            let mut state = shared.lock();
            if let Some(hold) = state.hold_mut(&key, generation) {
                hold.phase = HoldPhase::Foreign { next_try };
                hold.caught_up = true;
            }
            end_job_clock(&mut state, id);
            drop(state);
            shared.notify();
            return Ok(());
        }
        Ok(Some(WriterAcquire::Acquired { .. })) => {}
    }
    if overlay {
        clear_layer_failure(shared, &key);
    }
    let early = EarlyWatch::start(shared, &key, generation);
    let opened = match &layer {
        Some(layer) => layer_catch_up(shared, path, folder, layer, false, cancel, deadline_ms),
        None => open_index_writer(&db_path, shared.options.timing.store_busy_timeout)
            .map(|store| (store, None))
            .map_err(|e| classify_store_error(&e)),
    };
    if overlay && cancel.is_some_and(|flag| flag.load(Ordering::Acquire)) {
        drop(opened);
        early.stop(shared);
        release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
        return if deferred() { defer() } else { Ok(()) };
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
    if let Some(over) = lineage_refusal(path) {
        drop(store);
        early.stop(shared);
        release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
        end();
        return fail_open(shared, &key, generation, overlay, over.message());
    }
    end();
    install(shared, &key, generation, store, owed, early);
    Ok(())
}
