use std::path::Path;

use super::open_own_view_pinned::open_own_view_pinned;
use ::repo_state::Vcs;
use ::store::registry::RegistryState;
use ::store::{LayeredStore, StoreError};

pub(super) fn open_own_view(
    state_dir: &Path,
    registry: &RegistryState,
    vcs: &dyn Vcs,
    root: &Path,
    index_folder: Option<&str>,
) -> Option<Result<LayeredStore, StoreError>> {
    open_own_view_pinned(state_dir, registry, vcs, root, index_folder).map(|opened| opened.map(|(view, _)| view))
}
