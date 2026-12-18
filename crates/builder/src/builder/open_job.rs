use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use super::close_held_root::take_locks;
use super::close_released_store::close_released_store;
use super::queue_open::queue_open;
use super::rehold_root::rehold_root;
use super::request_layer_build::request_layer_build;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::layer_catch_up::layer_catch_up;
use super::open_index_writer::open_index_writer;
use super::service_shared::ServiceShared;
use super::start_hold_watch::start_hold_watch;
use super::stop_watch::stop_watch;
use crate::folder::{index_folder, is_rebuild_in_progress_in, release_writer_lock_in, try_acquire_writer_lock_in};
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path_in;
use ::watch_sync::classify_store_error;
use crate::seed::discard_index_files;
use crate::registry::{drop_marker, project_layer_of, ProjectKind};
use crate::JobKind;
use ::watch_sync::WatchSyncError;

pub(super) fn open_job(shared: &Arc<ServiceShared>, root: &str, folder: Option<&str>) -> Result<(), WatchSyncError> {
    let path = Path::new(root);
    let key = HoldKey::of(path, folder);
    let folder = key.folder.as_deref();
    let db_path = database_path_in(path, index_folder(folder).as_deref());
    let dir = &shared.options.state_dir;
    let layer = project_layer_of(dir, path);
    if layer.as_ref().is_some_and(|layer| layer.kind == ProjectKind::Index)
        && std::fs::read_to_string(drop_marker(dir, path)).ok().as_deref() == Some(folder.unwrap_or_default())
    {
        return replace_index(shared, &key);
    }
    let layer = layer.filter(|layer| layer.kind == ProjectKind::Overlay);
    let overlay = layer.is_some();
    let Some(generation) = begin_open(shared, &key, overlay) else { return Ok(()) };
    let fail = |message| failed(shared, &key, generation, overlay, message);
    if !overlay && !db_path.is_file() && !recover_failed_build(shared, &key, path) {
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
            if let Some(hold) = shared.lock().hold_mut(&key, generation) {
                hold.phase = HoldPhase::Foreign { next_try };
                hold.caught_up = true;
            }
            shared.notify();
            return Ok(());
        }
        Ok(Some(WriterAcquire::Acquired { .. })) => {}
    }
    let opened = match &layer {
        Some(layer) => discard_marked(&shared.options.state_dir, path, folder)
            .map_err(|error| WatchSyncError::Failed(error.to_string()))
            .and_then(|()| layer_catch_up(shared, path, folder, layer, false).map(|(store, _)| store)),
        None => open_index_writer(&db_path, shared.options.timing.store_busy_timeout)
            .map_err(|e| classify_store_error(&e)),
    };
    let store = match opened {
        Ok(store) => Arc::new(store),
        Err(error) => {
            release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
            return fail(error.message().to_string());
        }
    };
    install(shared, &key, generation, store);
    Ok(())
}

fn recover_failed_build(shared: &ServiceShared, key: &HoldKey, path: &Path) -> bool {
    shared.lock().failed_builds.contains(key)
        && super::admit_cold_build::admit_cold_build(path, false, shared.options.home.as_deref()).is_ok()
}

fn replace_index(shared: &ServiceShared, key: &HoldKey) -> Result<(), WatchSyncError> {
    let path = Path::new(&key.root);
    let folder = key.folder.as_deref();
    if prior_build(shared, key) {
        request_layer_build(&mut shared.lock(), key).map_err(WatchSyncError::Failed)?;
        shared.notify();
        return Ok(());
    }
    let mut state = shared.lock();
    if state.holds.get(key).is_some_and(|hold| hold.closed) {
        state.layer_builds_owed.insert(key.clone());
        return Ok(());
    }
    if state.queue.find_waiting(|job| {
        job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
    }).is_some() {
        return Ok(());
    }
    if !take_locks(path, folder, false) {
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
    rehold_root(shared, path, folder);
    result.map_err(|e| WatchSyncError::Failed(e.to_string()))?;
    let mut state = shared.lock();
    if state.building.contains(key) {
        queue_open(&mut state, key).map_err(WatchSyncError::Failed)?;
        shared.notify();
    }
    Ok(())
}

fn prior_build(shared: &ServiceShared, key: &HoldKey) -> bool {
    let mut state = shared.lock();
    while state.building.contains(key) {
        let waiting = state.queue.find_waiting(|job| {
            job.root == key.root && job.folder == key.folder && (job.kind.is_cold() || job.kind == JobKind::Seed)
        });
        if waiting.is_some() || state.stopping || state.holds.get(key).is_some_and(|hold| hold.closed) {
            return true;
        }
        state = shared.changed.wait(state).unwrap_or_else(|e| e.into_inner());
    }
    false
}

fn install(shared: &Arc<ServiceShared>, key: &HoldKey, generation: u64, store: Arc<::store::Store>) {
    let root = &key.root;
    let folder = key.folder.as_deref();
    let mut watch = start_hold_watch(shared, Path::new(root), key, generation, &store).map(Arc::new);
    let mut state = shared.lock();
    let stopping = state.stopping;
    let open = state.hold_mut(key, generation).is_some_and(|hold| !hold.closed) && !stopping;
    let queued = if open { state.queue.enqueue(JobKind::CatchUp, &key.root, folder, &[]).map(|_| ()) } else { Ok(()) };
    if open && queued.is_ok() {
        state.failed_builds.remove(key);
    }
    if let Some(hold) = state.hold_mut(key, generation) {
        hold.owner = true;
        hold.store = Some(store);
        hold.watch = if stopping { None } else { watch.take() };
        hold.phase = HoldPhase::Held;
        hold.caught_up = !open;
        hold.catch_up_owed = open && queued.is_err();
    }
    drop(state);
    shared.notify();
    if let Some(unused) = watch {
        stop_watch(shared, unused);
    }
    if let Err(e) = queued {
        shared.log(&format!("could not queue the catch-up of {root}: {e}"));
    }
}

fn begin_open(shared: &ServiceShared, key: &HoldKey, overlay: bool) -> Option<u64> {
    let mut state = shared.lock();
    let hold = state.holds.get(key).filter(|hold| !hold.closed)?;
    let mut generation = hold.generation;
    let mut retired = None;
    if hold.phase != HoldPhase::Opening {
        if !overlay || !state.layer_builds_owed.contains(key) {
            return None;
        }
        generation = state.next_generation;
        state.next_generation += 1;
        retired = state.holds.insert(key.clone(), Hold::opening(generation));
    }
    if overlay {
        let next = state.queue.find_waiting(|job| {
            job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
        });
        if next.is_none() {
            state.layer_builds_owed.remove(key);
        }
        state.layer_failures.remove(key);
    }
    drop(state);
    if let Some(old) = retired {
        let owner = old.owner;
        retire(shared, key, old);
        if owner {
            release_writer_lock_in(Path::new(&key.root), key.folder.as_deref(), WRITER_LOCK_FILE);
        }
    }
    Some(generation)
}

fn retire(shared: &ServiceShared, key: &HoldKey, old: Hold) -> bool {
    if let Some(watch) = old.watch {
        stop_watch(shared, watch);
    }
    drop(old.search);
    close_released_store(shared, &key.root, old.store)
}

fn discard_marked(state_dir: &Path, root: &Path, folder: Option<&str>) -> std::io::Result<()> {
    let marker = drop_marker(state_dir, root);
    if marker.try_exists()? && std::fs::read_to_string(&marker)? == folder.unwrap_or_default() {
        discard_index_files(root, folder)?;
        std::fs::remove_file(marker)?;
    }
    Ok(())
}

fn failed(
    shared: &ServiceShared,
    key: &HoldKey,
    generation: u64,
    overlay: bool,
    message: String,
) -> Result<(), WatchSyncError> {
    let mut state = shared.lock();
    if let Some(hold) = state.hold_mut(key, generation) {
        hold.phase = HoldPhase::Failed(message.clone());
        if overlay {
            state.layer_failures.insert(key.clone(), message.clone());
        }
    }
    drop(state);
    shared.notify();
    shared.log(&format!("Could not hold {}: {message}", key.root));
    Err(WatchSyncError::Failed(message))
}
