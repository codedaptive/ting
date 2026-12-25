use std::path::Path;

use super::hold_key::HoldKey;
use super::own_layer_built::own_layer_built;
use super::service_shared::ServiceShared;
use super::status_view::StatusView;
use super::LayerState;
use crate::registry::own_layer_folder;
use ::shared::git::default_vcs;
use ::watch_sync::WatchSyncError;

pub(super) fn layer_state_of(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
) -> Result<Option<LayerState>, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let path = Path::new(&key.root);
    if !own_layer_folder(&default_vcs(), path) {
        return Err(WatchSyncError::Failed(format!("{root} has no layer of its own")));
    }
    let view = match shared.try_lock_state() {
        Some(state) => std::sync::Arc::new(StatusView::new(&state)),
        None => shared.status_view(),
    };
    if let Some(answer) = view.layer_state(&key) {
        return Ok(Some(answer));
    }
    Ok(own_layer_built(shared, path, key.folder.as_deref()).then_some(LayerState::Built))
}
