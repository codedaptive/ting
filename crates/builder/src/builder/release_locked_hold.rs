use std::path::Path;
use std::sync::MutexGuard;
use std::time::Duration;

use super::close_released_store::close_released_store;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::stop_watch::stop_watch;
use crate::folder::release_writer_lock_in;
use ::host_lock::writer::WRITER_LOCK_FILE;

const RECHECK: Duration = Duration::from_secs(1);

pub(super) fn release_locked_hold(
    shared: &ServiceShared,
    mut state: MutexGuard<'_, ServiceState>,
    key: &HoldKey,
    free_writer: bool,
) -> bool {
    let generation = match state.holds.get_mut(key) {
        None => return true,
        Some(hold) if hold.closed => {
            let generation = hold.generation;
            while state.hold_mut(key, generation).is_some() {
                state = shared.wait(state, RECHECK);
            }
            return false;
        }
        Some(hold) => {
            hold.closed = true;
            hold.generation
        }
    };
    shared.notify();
    let busy = |job: &crate::QueuedJob| {
        job.folder == key.folder && (job.root == key.root || job.also_roots.contains(&key.root))
    };
    while state.queue.state().running.iter().any(busy) {
        state = shared.wait(state, RECHECK);
    }
    let Some(hold) = state.hold_mut(key, generation) else { return true };
    let (watch, store, owner) = (hold.watch.take(), hold.store.take(), std::mem::replace(&mut hold.owner, false));
    let search = hold.search.take();
    drop(state);
    if let Some(watch) = watch {
        stop_watch(shared, watch);
    }
    drop(search);
    let closed = close_released_store(shared, &key.root, store);
    if owner && free_writer {
        release_writer_lock_in(Path::new(&key.root), key.folder.as_deref(), WRITER_LOCK_FILE);
    }
    let mut state = shared.lock();
    if state.hold_mut(key, generation).is_some() {
        state.holds.remove(key);
    }
    drop(state);
    shared.notify();
    closed
}
