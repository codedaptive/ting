use std::path::Path;

use super::hold_key::HoldKey;
use super::layer_finished::layer_finished;
use super::own_layer_key::own_layer_key;
use super::service_shared::ServiceShared;
use super::status_view::StatusView;
use super::LayerState;
use crate::folder::index_folder;
use crate::registry::{own_layer_folder, project_layer_of, ProjectKind};
use ::shared::git::default_vcs;
use ::store::registry::StoreState;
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
    let own = own_layer_folder(&default_vcs(), path);
    if !own && !project_layer_of(dir, path).is_some_and(|layer| layer.kind == ProjectKind::Overlay) {
        return Err(WatchSyncError::Failed(format!("{root} is not registered as an overlay")));
    }
    let view = match shared.try_lock_state() {
        Some(state) => std::sync::Arc::new(StatusView::new(&state)),
        None => shared.status_view(),
    };
    if let Some(answer) = view.layer_state(&key) {
        return Ok(Some(answer));
    }
    if own {
        let key = own_layer_key(path, key.folder.as_deref());
        let built = shared.registry.read().is_ok_and(|registry| {
            registry.own_layers.iter().any(|layer| {
                layer.key == key && layer.generations.iter().any(|generation| {
                    Some(generation.generation) == layer.current_generation && generation.state == StoreState::Published
                })
            })
        });
        return Ok(built.then_some(LayerState::Built));
    }
    if Store::needs_rebuild(&database_path_in(path, index_folder(key.folder.as_deref()).as_deref())) {
        return Ok(Some(LayerState::OlderFormat));
    }
    Ok(layer_finished(dir, path, key.folder.as_deref()).then_some(LayerState::Built))
}
