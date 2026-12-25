use std::path::Path;

use crate::folder::index_folder;
use crate::registry::own_layer_folder;
use ::repo_state::Vcs;
use ::shared::git::default_vcs;
use ::store::location::index_dir_in;
use ::store::registry::{Registry, RegistryState};
use ::store::StoreError;

pub(super) fn open_own_layer_with<T>(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
    open: impl FnOnce(&RegistryState, &dyn Vcs) -> Option<Result<T, StoreError>>,
) -> Option<Result<T, StoreError>> {
    let vcs = default_vcs();
    if !own_layer_folder(&vcs, root) {
        return None;
    }
    let not_built = || StoreError::NoIndex { path: index_dir_in(root, index_folder(folder).as_deref()) };
    let registry = match Registry::open(state_dir) {
        Err(StoreError::NoIndex { .. }) => return Some(Err(not_built())),
        opened => opened.and_then(|registry| registry.read()),
    };
    Some(registry.and_then(|registry| open(&registry, &vcs).unwrap_or_else(|| Err(not_built()))))
}
