use std::path::Path;

use super::hold_key::HoldKey;
use super::request_layer_build::request_layer_build;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use crate::{JobKind, QueuedJob};

pub(super) fn queue_layer_build(shared: &ServiceShared, root: &Path, key: &HoldKey) -> bool {
    let settled = super::layer_settled::layer_settled(&shared.options.state_dir, root, key.folder.as_deref());
    let mut state = shared.lock();
    let mut current = key.clone();
    while let Some(base) = state.base_requests.remove(&current) {
        current = base;
    }
    if settled && !state.layer_failures.contains_key(key) {
        return false;
    }
    let owned = !state.layer_failures.contains_key(key)
        && state.holds.get(key).is_some_and(|hold| !hold.closed && hold.owner);
    let queued = state.queue.find_queued(|job| {
        !state.cancelled(&job.id)
            && (builds_layer(job, key, &state) || owned && catches_up(job, key))
    }).is_some();
    if !queued {
        let requested = request_layer_build(&mut state, key);
        drop(state);
        if let Err(error) = requested {
            shared.log(&format!("could not queue the open of {}: {error}", key.root));
        }
    }
    shared.notify();
    true
}

fn builds_layer(job: &QueuedJob, key: &HoldKey, state: &ServiceState) -> bool {
    super::opens_hold::opens_hold(job, key)
        && (job.kind != JobKind::Open || state.holds.get(key).is_some_and(|hold| !hold.closed))
}

fn catches_up(job: &QueuedJob, key: &HoldKey) -> bool {
    job.root == key.root
        && job.folder == key.folder
        && matches!(job.kind, JobKind::CatchUp | JobKind::Sync | JobKind::WatchSync)
}
