use std::path::Path;

use super::fail_open::fail_open;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use crate::folder::is_absent;
use ::watch_sync::WatchSyncError;

pub(super) fn fail_if_gone(
    shared: &ServiceShared,
    key: &HoldKey,
    generation: u64,
    overlay: bool,
    root: &str,
) -> Result<(), WatchSyncError> {
    if !is_absent(Path::new(root)) {
        return Ok(());
    }
    fail_open(shared, key, generation, overlay, format!("{root} is gone"))
}
