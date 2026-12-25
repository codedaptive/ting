use std::path::Path;

use super::hold_key::HoldKey;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::queue_owed_catch_up::queue_owed_catch_up;
use super::rearm_watch::rearm_watch;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use super::own_layer_built::own_layer_built;
use crate::registry::own_layer_folder;
use ::shared::git::default_vcs;

pub(super) fn hold_indexed(shared: &ServiceShared, root: &Path, key: HoldKey) -> EnsureOutcome {
    let folder = key.folder.as_deref();
    rearm_watch(shared, root, folder);
    match hold_root(shared, root, folder) {
        HoldResult::Rebuilding => EnsureOutcome::Building { root: key.root },
        HoldResult::Held => {
            let queued = queue_owed_catch_up(&mut shared.lock(), &HoldKey::of(root, folder));
            shared.notify();
            if let Some(line) = queued {
                shared.log(&line);
            }
            EnsureOutcome::Ready { root: key.root }
        }
        HoldResult::Opening | HoldResult::Failed(_) => {
            if own_layer_folder(&default_vcs(), root) && !own_layer_built(shared, root, folder) {
                EnsureOutcome::Building { root: key.root }
            } else {
                EnsureOutcome::Ready { root: key.root }
            }
        }
    }
}
