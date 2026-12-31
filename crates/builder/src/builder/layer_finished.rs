use std::path::Path;

use super::open_layer_base::open_layer_base;
use crate::folder::index_folder;
use crate::registry::{project_layer_of, ProjectKind};
use ::index::overlay::layer_has_finished_job;
use ::store::location::database_path_in;

pub fn layer_finished(state_dir: &Path, root: &Path, folder: Option<&str>) -> bool {
    let Some(layer) = project_layer_of(state_dir, root).filter(|layer| layer.kind == ProjectKind::Overlay) else {
        return false;
    };
    let Ok(base) = open_layer_base(state_dir, Path::new(&layer.base), folder) else {
        return false;
    };
    layer_has_finished_job(&database_path_in(root, index_folder(folder).as_deref()), Some(base))
}
