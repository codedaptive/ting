use std::path::Path;

use super::cold_start::ColdStart;
use crate::registry::own_layer_folder;
use crate::seed::is_finished_index;
use ::repo_state::Vcs;

pub(super) fn decide_cold_start(vcs: &dyn Vcs, root: &Path, folder: Option<&str>) -> ColdStart {
    if own_layer_folder(vcs, root) {
        return ColdStart::OwnLayer;
    }
    if is_finished_index(root, folder) {
        return ColdStart::AlreadyBuilt;
    }
    ColdStart::Build
}
