use std::path::Path;

use super::open_own_view::open_own_view;
use crate::registry::own_layer_folder;
use ::shared::git::default_vcs;
use ::store::registry::Registry;
use ::store::{LayeredStore, StoreError};

pub fn open_own_layer(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Option<Result<LayeredStore, StoreError>> {
    let vcs = default_vcs();
    if !own_layer_folder(&vcs, root) {
        return None;
    }
    match Registry::open(state_dir).ok()?.read() {
        Ok(registry) => open_own_view(state_dir, &registry, &vcs, root, folder),
        Err(error) => Some(Err(error)),
    }
}
