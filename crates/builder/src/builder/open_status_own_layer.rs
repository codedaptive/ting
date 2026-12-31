use std::path::Path;

use super::open_status_own_layer_with::open_status_own_layer_with;
use ::shared::git::default_vcs;
use ::store::{LayeredStore, StoreError};

pub fn open_status_own_layer(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Option<Result<LayeredStore, StoreError>> {
    open_status_own_layer_with(state_dir, root, folder, &default_vcs(), None, &|| ())
}
