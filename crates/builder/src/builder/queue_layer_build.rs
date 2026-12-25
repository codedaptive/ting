use std::path::Path;

use super::hold_key::HoldKey;
use super::own_layer_fresh::own_layer_fresh;
use super::request_layer_build::request_layer_build;
use super::retry_failed_graph::retry_failed_graph;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use crate::{JobKind, QueuedJob};
use ::shared::git::default_vcs;

pub(super) fn queue_layer_build(shared: &ServiceShared, root: &Path, key: &HoldKey) -> bool {
    let fresh = own_layer_fresh(shared, &default_vcs(), root, key.folder.as_deref());
    let mut state = shared.lock();
    retry_failed_graph(&mut state, key);
    if fresh && !state.layer_failures.contains_key(key) {
        return false;
    }
    let queued = state
        .queue
        .find_queued(|job| !state.cancelled(&job.id) && builds_layer(job, key, &state))
        .is_some();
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
