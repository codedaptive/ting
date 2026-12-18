use std::path::Path;

use super::open_layer_base::open_layer_base;
use ::index::overlay::base_claim;
use super::claim_moving::claim_moving;

pub(super) fn base_moving(dir: &Path, root: &Path, folder: Option<&str>) -> bool {
    open_layer_base(dir, root, folder).is_ok_and(|base| claim_moving(base_claim(base.as_ref())))
}
