use std::path::Path;

use super::hold_key::HoldKey;
use super::release_locked_hold::release_locked_hold;
use super::service_shared::ServiceShared;

pub(super) fn release_root(shared: &ServiceShared, root: &str, folder: Option<&str>) {
    let key = HoldKey::of(Path::new(root), folder);
    let mut state = shared.lock();
    state.open_intents.remove(&key);
    release_locked_hold(shared, state, &key, true);
}
