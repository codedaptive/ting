//! `refused_discard_outcome`: the `ensure` answer once `discard_abandoned_root` refused a root.

use std::path::Path;

use super::hold_indexed::hold_indexed;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use crate::folder::is_rebuild_in_progress_in;
use crate::seed::is_abandoned_index;

pub(super) fn refused_discard_outcome(shared: &ServiceShared, root: &Path, key: HoldKey) -> EnsureOutcome {
    if shared.lock().building.contains(&key) {
        return EnsureOutcome::Building { root: key.root };
    }
    let folder = key.folder.as_deref();
    if is_abandoned_index(root, &|p| is_rebuild_in_progress_in(p, folder), folder) {
        return EnsureOutcome::NoIndex { unbuilt: None };
    }
    hold_indexed(shared, root, key)
}
