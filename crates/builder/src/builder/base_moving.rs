use std::path::Path;

use super::claim_moving::claim_moving;
use super::open_layer_base_held::open_layer_base_held;
use ::index::overlay::base_claim;

pub(super) fn base_moving(dir: &Path, root: &Path, folder: Option<&str>) -> bool {
    open_layer_base_held(dir, root, folder).is_ok_and(|base| claim_moving(base_claim(base.store.as_ref())))
}
