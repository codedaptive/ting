use crate::hold::{HoldKey, HoldPhase};
use crate::opening::{hold_root, HoldResult};
use crate::service_shared::ServiceShared;
use crate::service_state::ServiceState;
use builder_protocol::EnsureOutcome;
use builder_queue::JobKind;
use std::path::Path;

/// Re-arms the watcher of `root`'s hold in `key`'s folder when lock contention parked it, then holds that index
/// (`hold_root`): a rebuild, or a seed, cold build or discard of it under way here, answers `building` with nothing
/// opened; every other outcome of the hold answers `ready` under `key`'s root. A held root whose first catch-up failed for good has it queued again
/// (`queue_owed_catch_up`).
pub fn hold_indexed(shared: &ServiceShared, root: &Path, key: HoldKey) -> EnsureOutcome {
    let folder = key.folder.as_deref();
    rearm_watch(shared, root, folder);
    match hold_root(shared, root, folder) {
        HoldResult::Rebuilding => EnsureOutcome::Building { root: key.root },
        HoldResult::Held => {
            let queued = queue_owed_catch_up(&mut shared.lock(), &HoldKey::of(root, folder));
            shared.notify();
            if let Some(line) = queued {
                shared.log(&line);
            }
            EnsureOutcome::Ready { root: key.root }
        }
        HoldResult::Opening | HoldResult::Failed(_) => EnsureOutcome::Ready { root: key.root },
    }
}

/// Queues one catch-up of `key` when its hold owes one (`catch_up_owed`) and can take it: open, owned by this
/// process, held, and the service not stopping; the debt is cleared once the job is queued. Does nothing otherwise.
/// The caller announces the change (`notify`) so the runner sees the job. Returns a line to log when the catch-up
/// could not be queued; the hold then still owes it.
pub(crate) fn queue_owed_catch_up(state: &mut ServiceState, key: &HoldKey) -> Option<String> {
    let owed = state
        .holds
        .get(key)
        .is_some_and(|hold| hold.catch_up_owed && !hold.closed && hold.owner && hold.phase == HoldPhase::Held);
    if !owed || state.stopping {
        return None;
    }
    if let Err(e) = state.queue.enqueue(JobKind::CatchUp, &key.root, key.folder.as_deref(), &[]) {
        return Some(format!("could not queue the catch-up of {}: {e}", key.root));
    }
    if let Some(hold) = state.holds.get_mut(key) {
        hold.catch_up_owed = false;
    }
    None
}

/// Calls `WatchSync::rearm_after_lock_contention` on the watcher of the hold of `root`'s index in `folder`: the fork's re-arm when a
/// caller next uses the graph, here when a tool call reaches the builder (an `ensure` or a `caughtUp`). The watcher's
/// own 30 s cooldown keeps many calls from hammering a long-lived writer. The re-arm starts a watcher, which can take
/// a while on a large tree, so it runs with the service's lock released, on a handle of its own, which it lets go
/// before it announces. Logs the re-arm. Nothing for a root not held, released, or without a watcher.
pub(crate) fn rearm_watch(shared: &ServiceShared, root: &Path, folder: Option<&str>) {
    let key = HoldKey::of(root, folder);
    let watch = {
        let state = shared.lock();
        state.holds.get(&key).filter(|hold| !hold.closed && !state.stopping).and_then(|hold| hold.watch.clone())
    };
    let Some(watch) = watch else { return };
    let rearmed = watch.rearm_after_lock_contention();
    drop(watch);
    shared.notify();
    if rearmed {
        shared.log(&format!("Re-armed file watcher for {}; full catch-up pending.", key.root));
    }
}
