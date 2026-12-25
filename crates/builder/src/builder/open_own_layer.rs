use std::path::Path;

use super::open_own_view::open_own_view;
use crate::folder::index_folder;
use crate::registry::own_layer_folder;
use ::shared::git::default_vcs;
use ::store::location::index_dir_in;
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
    let not_built = || StoreError::NoIndex { path: index_dir_in(root, index_folder(folder).as_deref()) };
    let registry = match Registry::open(state_dir) {
        Err(StoreError::NoIndex { .. }) => return Some(Err(not_built())),
        opened => opened.and_then(|registry| registry.read()),
    };
    Some(registry.and_then(|registry| {
        open_own_view(state_dir, &registry, &vcs, root, folder).unwrap_or_else(|| Err(not_built()))
    }))
}
