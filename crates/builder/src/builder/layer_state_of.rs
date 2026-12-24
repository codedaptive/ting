use std::path::Path;

use super::hold_key::HoldKey;
use super::layer_finished::layer_finished;
use super::index_needs_rebuild::index_needs_rebuild;
use super::service_shared::ServiceShared;
use super::status_view::StatusView;
use super::LayerState;
use crate::folder::index_folder;
use crate::registry::{project_layer_of, ProjectKind};
use ::store::location::database_path_in;
use ::watch_sync::WatchSyncError;

pub(super) fn layer_state_of(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
) -> Result<Option<LayerState>, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let path = Path::new(&key.root);
    let dir = &shared.options.state_dir;
    let overlay = project_layer_of(dir, path).is_some_and(|layer| layer.kind == ProjectKind::Overlay);
    let view = || match shared.try_lock_state() {
        Some(state) => std::sync::Arc::new(StatusView::new(&state)),
        None => shared.status_view(),
    };
    if crate::folder::is_absent(path) {
        if overlay {
            return Ok(Some(LayerState::Failed { message: format!("{} is gone", key.root) }));
        }
        if let Some(message) = view().failures.get(&key) {
            return Ok(Some(LayerState::Failed { message: message.clone() }));
        }
    }
    if !overlay {
        return Err(WatchSyncError::Failed(format!("{root} is not registered as an overlay")));
    }
    if let Some(answer) = view().layer_state(&key) {
        return Ok(Some(answer));
    }
    if index_needs_rebuild(&database_path_in(path, index_folder(key.folder.as_deref()).as_deref())) {
        return Ok(Some(LayerState::OlderFormat));
    }
    Ok(layer_finished(dir, path, key.folder.as_deref()).then_some(LayerState::Built))
}
