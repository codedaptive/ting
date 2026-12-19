use std::path::{Path, PathBuf};

use crate::folder::index_folder;
use crate::registry::project_layer_of;
use ::store::location::database_path_in;

pub(super) fn nearest_root(state_dir: &Path, path: &Path, folder: Option<&str>) -> PathBuf {
    let data_folder = index_folder(folder);
    path.ancestors()
        .find(|dir| {
            database_path_in(dir, data_folder.as_deref()).is_file() || project_layer_of(state_dir, dir).is_some()
        })
        .unwrap_or(path)
        .to_path_buf()
}
