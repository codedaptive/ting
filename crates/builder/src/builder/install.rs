use std::path::Path;
use std::sync::Arc;

use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::service_shared::ServiceShared;
use super::start_hold_watch::start_hold_watch;
use super::stop_watch::stop_watch;
use crate::folder::mark_writer_ready_in;
use crate::JobKind;

pub(super) fn install(
    shared: &Arc<ServiceShared>,
    key: &HoldKey,
    generation: u64,
    store: Arc<::store::Store>,
    catch_up_owed: bool,
) {
    let root = &key.root;
    let folder = key.folder.as_deref();
    let mut watch = start_hold_watch(shared, Path::new(root), key, generation, &store).map(Arc::new);
    let mut state = shared.lock();
    let stopping = state.stopping;
    let open = state.hold_mut(key, generation).is_some_and(|hold| !hold.closed) && !stopping;
    let catch_up = open && catch_up_owed;
    let queued =
        if catch_up { state.queue.enqueue(JobKind::CatchUp, &key.root, folder, &[]).map(|_| ()) } else { Ok(()) };
    if open && queued.is_ok() {
        state.failed_builds.remove(key);
    }
    if let Some(hold) = state.hold_mut(key, generation) {
        hold.owner = true;
        hold.store = Some(store);
        hold.watch = if stopping { None } else { watch.take() };
        hold.phase = HoldPhase::Held;
        hold.caught_up = !catch_up;
        hold.catch_up_owed = catch_up && queued.is_err();
    }
    drop(state);
    if open && !catch_up {
        if let Err(e) = mark_writer_ready_in(Path::new(root), folder) {
            shared.log(&format!("could not mark the writer of {root} ready: {e}"));
        }
    }
    shared.notify();
    if let Some(unused) = watch {
        stop_watch(shared, unused);
    }
    if let Err(e) = queued {
        shared.log(&format!("could not queue the catch-up of {root}: {e}"));
    }
}
