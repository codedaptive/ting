use std::path::Path;

use super::hold_key::HoldKey;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::queue_owed_catch_up::queue_owed_catch_up;
use super::rearm_watch::rearm_watch;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use crate::folder::index_folder;
use crate::registry::{project_layer_of, ProjectKind};
use ::store::location::database_path_in;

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
        result @ (HoldResult::Opening | HoldResult::Failed(_)) => {
            let overlay = project_layer_of(&shared.options.state_dir, root)
                .is_some_and(|layer| layer.kind == ProjectKind::Overlay);
            if overlay
                && (matches!(result, HoldResult::Failed(_))
                    || !database_path_in(root, index_folder(folder).as_deref()).is_file())
            {
                EnsureOutcome::Building { root: key.root }
            } else {
                EnsureOutcome::Ready { root: key.root }
            }
        }
    }
}
