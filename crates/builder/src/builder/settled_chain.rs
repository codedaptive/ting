use std::path::Path;

use super::open_layer_base::open_layer_base;

pub(super) fn settled_chain(state_dir: &Path, base_root: &Path, folder: Option<&str>) -> Option<String> {
    let base = open_layer_base(state_dir, base_root, folder).ok()?;
    ::index::overlay::base_claim(base.as_ref()).ok().map(|claim| claim.chain)
}
