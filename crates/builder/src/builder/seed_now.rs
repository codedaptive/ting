use super::seed_and_register::seed_and_register;
use super::service_shared::ServiceShared;
use crate::registry::register_project_with;
use crate::seed::{discard_replaced_index, seed_from_sibling};
use crate::QueuedJob;
use ::repo_state::git_common_dir;
use ::shared::git::default_vcs;
use ::watch_sync::WatchSyncError;

pub(super) fn seed_now(shared: &ServiceShared, job: &QueuedJob) -> Result<(), WatchSyncError> {
    let folder = job.folder.as_deref();
    seed_and_register(
        shared,
        job,
        |source, target, store| seed_from_sibling(target, source, store, folder),
        |target, options| {
            let discard = |root: &std::path::Path| discard_replaced_index(root, folder);
            register_project_with(&shared.options.state_dir, target, options, &discard).map(|_| ())
        },
        |target| git_common_dir(&default_vcs(), target),
    )
}
