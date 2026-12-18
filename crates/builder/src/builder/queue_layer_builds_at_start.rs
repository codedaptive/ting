use std::path::Path;

use super::hold_key::HoldKey;
use super::layer_finished::layer_finished;
use super::queue_open::queue_open;
use super::service_state::ServiceState;
use crate::registry::{drop_marker, list_registered_projects, project_layer_of, ProjectKind};
use crate::BuilderQueueError;

pub(super) fn queue_layer_builds_at_start(state: &mut ServiceState, state_dir: &Path) -> Result<(), BuilderQueueError> {
    for project in list_registered_projects(state_dir) {
        let root = Path::new(&project.root);
        if !project_layer_of(state_dir, root).is_some_and(|layer| layer.kind == ProjectKind::Overlay) {
            continue;
        }
        let marker = std::fs::read_to_string(drop_marker(state_dir, root)).ok();
        let key = HoldKey::of(root, marker.as_deref());
        if !layer_finished(state_dir, root, key.folder.as_deref()) {
            queue_open(state, &key).map_err(BuilderQueueError::Kit)?;
        }
    }
    Ok(())
}
