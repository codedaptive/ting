use super::own_layer_built_in;
use crate::projects::folder_key;
use ::store::location::is_initialized_in;
use std::path::Path;

pub fn index_built_in(state_dir: Option<&Path>, root: &Path, folder: Option<&str>) -> bool {
    state_dir
        .and_then(|state| own_layer_built_in(state, root, folder_key(root, folder).as_deref()))
        .unwrap_or_else(|| is_initialized_in(root, folder))
}
