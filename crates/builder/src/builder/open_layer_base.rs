use std::path::Path;

use super::open_own_layer::open_own_layer;
use crate::folder::index_folder;
use ::store::location::database_path_in;
use ::store::{OverlayBase, Store, StoreError};

pub fn open_layer_base(
    state_dir: &Path,
    base_root: &Path,
    folder: Option<&str>,
) -> Result<Box<dyn OverlayBase>, StoreError> {
    if let Some(view) = open_own_layer(state_dir, base_root, folder) {
        return Ok(Box::new(view?));
    }
    Ok(Box::new(Store::open_reader(&database_path_in(base_root, index_folder(folder).as_deref()))?))
}
