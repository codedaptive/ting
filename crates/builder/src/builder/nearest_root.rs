use std::path::{Path, PathBuf};

use crate::folder::index_folder;
use crate::registry::own_layer_folder;
use ::shared::git::{default_vcs, git_root_by_stat};
use ::store::location::database_path_in;

pub(super) fn nearest_root(path: &Path, folder: Option<&str>) -> PathBuf {
    let data_folder = index_folder(folder);
    let layered = git_root_by_stat(path).filter(|checkout| own_layer_folder(&default_vcs(), checkout));
    path.ancestors()
        .find(|dir| {
            database_path_in(dir, data_folder.as_deref()).is_file() || layered.as_deref() == Some(*dir)
        })
        .unwrap_or(path)
        .to_path_buf()
}
