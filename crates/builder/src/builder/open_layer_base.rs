use std::path::Path;

use super::open_layer_base_held::open_layer_base_held;
use ::store::{OverlayBase, StoreError};

pub fn open_layer_base(
    state_dir: &Path,
    base_root: &Path,
    folder: Option<&str>,
) -> Result<Box<dyn OverlayBase>, StoreError> {
    open_layer_base_held(state_dir, base_root, folder).map(|base| base.store)
}
