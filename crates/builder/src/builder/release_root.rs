use std::path::Path;

use super::hold_key::HoldKey;
use super::release_hold::release_hold;
use super::service_shared::ServiceShared;

pub(super) fn release_root(shared: &ServiceShared, root: &str, folder: Option<&str>) {
    let key = HoldKey::of(Path::new(root), folder);
    shared.lock().open_intents.remove(&key);
    release_hold(shared, &key, true);
}
