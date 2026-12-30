use super::own_layer_present_of;
use crate::projects::folder_key;
use ::store::location::status_is_initialized_in;
use ::store::StoreError;
use std::path::Path;

pub fn status_index_built_in(
    state_dir: Option<&Path>,
    root: &Path,
    folder: Option<&str>,
) -> Result<bool, StoreError> {
    state_dir
        .and_then(|state| {
            own_layer_present_of(&::builder::open_status_own_layer(state, root, folder_key(root, folder).as_deref()))
        })
        .map_or_else(|| status_is_initialized_in(root, folder), Ok)
}
