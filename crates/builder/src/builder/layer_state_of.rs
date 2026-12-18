use std::path::Path;

use super::hold_key::HoldKey;
use super::layer_finished::layer_finished;
use super::service_shared::ServiceShared;
use super::LayerState;
use crate::registry::{project_layer_of, ProjectKind};
use crate::{JobKind, QueuedJob};
use ::watch_sync::WatchSyncError;

pub(super) fn layer_state_of(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
) -> Result<LayerState, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let path = Path::new(&key.root);
    let dir = &shared.options.state_dir;
    if !project_layer_of(dir, path).is_some_and(|layer| layer.kind == ProjectKind::Overlay) {
        return Err(WatchSyncError::Failed(format!("{root} is not registered as an overlay")));
    }
    {
        let state = shared.lock();
        let queue = state.queue.state();
        let opens_layer = |job: &QueuedJob| {
            job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
        };
        if queue.running.iter().any(|job| opens_layer(job) && !state.cancelled(&job.id)) {
            return Ok(LayerState::Running);
        }
        if let Some(message) = state.layer_failures.get(&key) {
            return Ok(LayerState::Failed { message: message.clone() });
        }
        if queue.waiting.iter().any(opens_layer) || state.layer_builds_owed.contains(&key) {
            return Ok(LayerState::Queued);
        }
    }
    if layer_finished(dir, path, key.folder.as_deref()) {
        return Ok(LayerState::Built);
    }
    Ok(LayerState::Queued)
}
