use ::store::StoreError;
use std::path::Path;

pub fn own_layer_built_in(state_dir: &Path, root: &Path, folder: Option<&str>) -> Option<bool> {
    ::builder::open_own_layer(state_dir, root, folder)
        .map(|opened| !matches!(opened, Err(StoreError::NoIndex { .. })))
}
