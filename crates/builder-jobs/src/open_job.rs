use crate::layer::layer_catch_up;
use builder_folder::{index_folder, is_rebuild_in_progress_in, release_writer_lock_in, try_acquire_writer_lock_in};
use builder_holds::{start_hold_watch, stop_watch, HoldKey, HoldPhase, ServiceShared};
use builder_queue::JobKind;
use builder_registry::project_layer_of;
use index_data::ProjectKind;
use host_lock::writer::{WriterAcquire, WRITER_LOCK_FILE};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;
use store_location::database_path_in;
use store_handle::Store;
use watch_sync_errors::{classify_store_error, WatchSyncError};

/// The fork's `openWritable` and what follows it, for the hold of `root`'s index in `folder` (the job's; every lock
/// file, database and watcher below is that folder's): take `writer.pid` of `root` with mode `builder`, open its store
/// for writing, start the watcher (`start_hold_watch`) and queue the catch-up (neither is kept once the service is
/// stopping). An index root's store is its index, opened with the service's `store_busy_timeout` (the store's open
/// runs its migrations). A layer root (an overlay layer record, `project_layer_of`) needs no file on disk: its store
/// is the overlay's write handle from `layer_catch_up`, which builds the overlay when it is missing or stale and
/// finishes a build that stopped partway. Nothing is done for a hold released while the job waited. When a rebuild
/// holds the root (`is_rebuild_in_progress_in`: another live process's `rebuild.pid`, so `writer.pid` is not taken) or
/// another live process owns `writer.pid`, the hold serves nothing and is tried again after `own_retry`
/// (`poll_tick`); that is not a failure.
/// Fails when an index root has no index, or `writer.pid` cannot be taken (neither has taken it), or the store cannot
/// be opened or the layer caught up (another connection holding SQLite's lock past the busy timeout too), with
/// `writer.pid` let go in this last case.
pub(crate) fn open_job(shared: &Arc<ServiceShared>, root: &str, folder: Option<&str>) -> Result<(), WatchSyncError> {
    let path = Path::new(root);
    let key = HoldKey::of(path, folder);
    let folder = key.folder.as_deref();
    let db_path = database_path_in(path, index_folder(folder).as_deref());
    let layer = project_layer_of(&shared.options.state_dir, path).filter(|layer| layer.kind == ProjectKind::Overlay);
    let state = shared.lock();
    let generation = match state.holds.get(&key) {
        Some(hold) if !hold.closed && hold.phase == HoldPhase::Opening => hold.generation,
        _ => return Ok(()),
    };
    if layer.is_none() && !db_path.is_file() {
        drop(state);
        return failed(shared, &key, generation, format!("{root} has no index"));
    }
    // `None`: a rebuild holds the root, so `writer.pid` is not taken.
    let writer = if is_rebuild_in_progress_in(path, folder) {
        Ok(None)
    } else {
        try_acquire_writer_lock_in(path, folder, "builder", WRITER_LOCK_FILE).map(Some)
    };
    drop(state);
    match writer {
        Err(e) => return failed(shared, &key, generation, format!("could not take the writer lock of {root}: {e}")),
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
        Some(layer) => layer_catch_up(shared, path, folder, layer, false).map(|(store, _)| store),
        None => Store::open_writer_with_busy_timeout(&db_path, shared.options.timing.store_busy_timeout)
            .map_err(|e| classify_store_error(&e.into())),
    };
    let store = match opened {
        Ok(store) => Arc::new(store),
        Err(error) => {
            release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
            return failed(shared, &key, generation, error.message().to_string());
        }
    };
    let mut watch = start_hold_watch(shared, path, &key, generation, &store).map(Arc::new);
    let mut state = shared.lock();
    let stopping = state.stopping;
    let open = state.hold_mut(&key, generation).is_some_and(|hold| !hold.closed) && !stopping;
    let queued = if open { state.queue.enqueue(JobKind::CatchUp, &key.root, folder, &[]).map(|_| ()) } else { Ok(()) };
    // A release waits for this job before it tears the hold down, so the hold is still there to take what it opened.
    // A stopping service has already taken its holds' watchers out, so this one is not installed but stopped here.
    if let Some(hold) = state.hold_mut(&key, generation) {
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
    Ok(())
}

/// Records the failed open on the hold (its `hold_root` caller answers with it), logs it (an open that outlasted
/// the caller's wait has no caller left to tell), and fails the job with it.
fn failed(shared: &ServiceShared, key: &HoldKey, generation: u64, message: String) -> Result<(), WatchSyncError> {
    if let Some(hold) = shared.lock().hold_mut(key, generation) {
        hold.phase = HoldPhase::Failed(message.clone());
    }
    shared.notify();
    shared.log(&format!("Could not hold {}: {message}", key.root));
    Err(WatchSyncError::Failed(message))
}
