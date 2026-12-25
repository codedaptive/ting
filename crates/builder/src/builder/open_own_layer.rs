use std::path::Path;

use super::open_own_layer_with::open_own_layer_with;
use super::open_own_view::open_own_view;
use ::store::{LayeredStore, StoreError};

pub fn open_own_layer(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Option<Result<LayeredStore, StoreError>> {
    open_own_layer_with(state_dir, root, folder, |registry, vcs| open_own_view(state_dir, registry, vcs, root, folder))
}
