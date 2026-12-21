use std::path::Path;

use super::fail_open_in::fail_open_in;
use super::gone_below::gone_below;
use super::hold_key::HoldKey;
use super::nearest_root::nearest_root;
use super::service_shared::ServiceShared;
use ::shared::git::canonical_path;

pub(super) fn gone_layer_failure(
    shared: &ServiceShared,
    project_path: &str,
    folder: Option<&str>,
) -> Option<String> {
    let dir = &shared.options.state_dir;
    let root = nearest_root(dir, &canonical_path(Path::new(project_path)), folder);
    let gone = gone_below(dir, &root)?;
    let key = HoldKey::of(&root, folder);
    let message = format!("{gone} is gone");
    fail_open_in(&mut shared.lock(), &key, None, true, &message);
    shared.notify();
    Some(message)
}
