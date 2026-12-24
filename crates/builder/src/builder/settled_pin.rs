use std::path::Path;

use super::open_layer_base_held::open_layer_base_held;

pub(super) fn settled_pin(state_dir: &Path, base_root: &Path, folder: Option<&str>) -> Option<u64> {
    let base = open_layer_base_held(state_dir, base_root, folder).ok()?;
    ::index::overlay::base_claim(base.store.as_ref()).ok().map(|claim| claim.pin)
}
