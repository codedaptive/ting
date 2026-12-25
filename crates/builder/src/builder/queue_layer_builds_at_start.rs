use std::path::Path;

use super::hold_key::HoldKey;
use super::layer_finished::layer_finished;
use super::queue_open::queue_open;
use super::index_needs_rebuild::index_needs_rebuild;
use super::service_shared::ServiceShared;
use crate::folder::index_folder;
use crate::registry::{drop_marker, list_registered_projects, project_layer_of, ProjectKind};
use ::store::location::database_path_in;

pub(super) fn queue_layer_builds_at_start(shared: &ServiceShared) {
    if shared.lock().stopping {
        return;
    }
    let state_dir = &shared.options.state_dir;
    for project in list_registered_projects(state_dir) {
        if shared.lock().stopping {
            return;
        }
        let root = Path::new(&project.root);
        if !project_layer_of(state_dir, root).is_some_and(|layer| layer.kind == ProjectKind::Overlay) {
            continue;
        }
        let marker = std::fs::read_to_string(drop_marker(state_dir, root)).ok();
        let key = HoldKey::of(root, marker.as_deref());
        let folder = key.folder.as_deref();
        if index_needs_rebuild(&database_path_in(root, index_folder(folder).as_deref()))
            || layer_finished(state_dir, root, folder)
        {
            continue;
        }
        let mut state = shared.lock();
        if state.stopping {
            return;
        }
        if state.holds.contains_key(&key) {
            continue;
        }
        let result = queue_open(&mut state, &key);
        drop(state);
        match result {
            Ok(_) => shared.notify(),
            Err(error) => shared.log(&format!("could not queue the open of {}: {error}", key.root)),
        }
    }
}
