use std::path::Path;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::QueuePlace;
use ::shared::git::canonical_path;

pub(super) fn sync_place_of(shared: &ServiceShared, root: &str, folder: Option<&str>) -> Option<QueuePlace> {
    let key = HoldKey::of(&canonical_path(Path::new(root)), folder);
    shared.status_view().sync_place(&key, &shared.options.state_dir)
}
