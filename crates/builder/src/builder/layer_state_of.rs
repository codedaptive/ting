use std::path::Path;

use super::hold_key::HoldKey;
use super::layer_finished::layer_finished;
use super::service_shared::ServiceShared;
use super::LayerState;
use crate::folder::index_folder;
use crate::registry::{project_layer_of, ProjectKind};
use crate::{JobKind, QueuedJob};
use ::store::location::database_path_in;
use ::store::Store;
use ::watch_sync::WatchSyncError;

pub(super) fn layer_state_of(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
) -> Result<Option<LayerState>, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let path = Path::new(&key.root);
    let dir = &shared.options.state_dir;
    if !project_layer_of(dir, path).is_some_and(|layer| layer.kind == ProjectKind::Overlay) {
        return Err(WatchSyncError::Failed(format!("{root} is not registered as an overlay")));
    }
    if let Some(state) = shared.try_lock_state() {
        let queue = state.queue.state();
        let opens_layer = |job: &QueuedJob| {
            job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
        };
        if queue.running.iter().any(|job| opens_layer(job) && !state.cancelled(&job.id)) {
            return Ok(Some(LayerState::Running));
        }
        if let Some(message) = state.layer_failures.get(&key) {
            return Ok(Some(LayerState::Failed { message: message.clone() }));
        }
        if queue.waiting.iter().any(opens_layer) || state.layer_builds_owed.contains(&key) {
            return Ok(Some(LayerState::Queued));
        }
    } else if let Some(answer) = shared.status_view().layer_state(&key) {
        return Ok(Some(answer));
    }
    if Store::needs_rebuild(&database_path_in(path, index_folder(key.folder.as_deref()).as_deref())) {
        return Ok(Some(LayerState::OlderFormat));
    }
    Ok(layer_finished(dir, path, key.folder.as_deref()).then_some(LayerState::Built))
}
