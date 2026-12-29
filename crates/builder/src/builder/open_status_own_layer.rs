use std::path::Path;

use super::layer_open_mode::LayerOpenMode;
use ::store::{LayeredStore, StoreError};

pub fn open_status_own_layer(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Option<Result<LayeredStore, StoreError>> {
    LayerOpenMode::Status.open_own_layer_with(state_dir, root, folder, |registry, vcs| {
        LayerOpenMode::Status.open_own_view(state_dir, registry, vcs, root, folder)
    })
}
