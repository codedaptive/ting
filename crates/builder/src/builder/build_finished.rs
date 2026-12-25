use std::path::Path;

use super::open_own_layer::open_own_layer;
use crate::folder::index_folder;
use ::index::overlay::layer_has_finished_job;
use ::store::location::database_path_in;

pub fn build_finished(state_dir: &Path, root: &Path, folder: Option<&str>) -> bool {
    match open_own_layer(state_dir, root, folder) {
        Some(view) => view.is_ok(),
        None => layer_has_finished_job(&database_path_in(root, index_folder(folder).as_deref()), None),
    }
}
