use std::collections::HashMap;

use super::hold_key::HoldKey;

pub(super) fn request_base(
    requests: &mut HashMap<HoldKey, HoldKey>,
    layer: HoldKey,
    base: &HoldKey,
    underway: bool,
    claimed: bool,
) -> bool {
    if claimed && !underway {
        return false;
    }
    requests.insert(layer, base.clone()).as_ref() != Some(base) && !underway
}
