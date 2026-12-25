use std::path::{Path, PathBuf};

use super::cold_start::ColdStart;
use crate::folder::index_folder;
use crate::registry::{copy_in_applies, own_layer_folder};
use crate::seed::is_finished_index;
use ::repo_state::Vcs;
use ::store::location::database_path_in;

pub(super) fn decide_cold_start(
    state_dir: &Path,
    vcs: &dyn Vcs,
    root: &Path,
    folder: Option<&str>,
    find: &dyn Fn(&Path, Option<&str>) -> Option<(PathBuf, PathBuf)>,
) -> ColdStart {
    if own_layer_folder(vcs, root) {
        return ColdStart::OwnLayer;
    }
    if is_finished_index(root, folder) {
        return ColdStart::AlreadyBuilt;
    }
    if database_path_in(root, index_folder(folder).as_deref()).is_file() || !copy_in_applies(state_dir, vcs, root) {
        return ColdStart::Build;
    }
    match find(root, folder) {
        Some((_, source)) => ColdStart::Seed(source),
        None => ColdStart::Build,
    }
}
