use super::own_layer_built_of;
use std::path::Path;

pub fn own_layer_built_in(state_dir: &Path, root: &Path, folder: Option<&str>) -> Option<bool> {
    own_layer_built_of(&::builder::open_own_layer(state_dir, root, folder))
}
