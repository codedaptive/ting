use std::path::Path;
use std::time::Duration;

use super::close_released_store::close_released_store;
use super::hold_key::HoldKey;
use super::queue_open::queue_open;
use super::release_end::ReleaseEnd;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::stop_watch::stop_watch;
use super::store_close::StoreClose;
use crate::folder::release_writer_lock_in;
use ::host_lock::writer::WRITER_LOCK_FILE;

const RECHECK: Duration = Duration::from_secs(1);

pub(super) fn release_hold(shared: &ServiceShared, key: &HoldKey, free_writer: bool) -> ReleaseEnd {
    let mut state = shared.lock();
    let generation = match state.holds.get_mut(key) {
        None => return ReleaseEnd::Closed,
        Some(hold) if hold.closed => {
            let generation = hold.generation;
            while !state.stopping && state.hold_mut(key, generation).is_some() {
                state = shared.wait(state, RECHECK);
            }
            return if state.hold_mut(key, generation).is_some() {
                ReleaseEnd::Stopping
            } else {
                ReleaseEnd::AfterOtherRelease
            };
        }
        Some(hold) => {
            hold.closed = true;
            hold.generation
        }
    };
    shared.notify();
    let busy = |job: &crate::QueuedJob| job.folder == key.folder && job.root == key.root;
    while state.queue.state().running.iter().any(busy) {
        state = shared.wait(state, RECHECK);
    }
    let Some(hold) = state.hold_mut(key, generation) else { return ReleaseEnd::Closed };
    let (watch, store, owner) = (hold.watch.take(), hold.store.take(), std::mem::replace(&mut hold.owner, false));
    drop(hold.lineage.take());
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
    let result = finish_release(&mut shared.lock(), key, generation);
    shared.notify();
    if let Err(error) = result {
        shared.log(&format!("could not queue the open of {}: {error}", key.root));
    }
    match closed {
        StoreClose::Closed => ReleaseEnd::Closed,
        StoreClose::StillOpen => ReleaseEnd::StillOpen,
        StoreClose::CloseFailed(message) => ReleaseEnd::CloseFailed(message),
    }
}

fn finish_release(state: &mut ServiceState, key: &HoldKey, generation: u64) -> Result<(), String> {
    if state.hold_mut(key, generation).is_none() {
        return Ok(());
    }
    state.holds.remove(key);
    if !state.stopping && state.layer_builds_owed.remove(key) {
        queue_open(state, key)?;
    }
    Ok(())
}
