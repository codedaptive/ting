use super::clear_layer_failure::clear_layer_failure;
use super::hold_key::HoldKey;
use super::seed_and_register::seed_and_register;
use super::service_shared::ServiceShared;
use crate::registry::register_project_with;
use crate::seed::{discard_replaced_index, seed_until_cancelled, SeedError};
use crate::QueuedJob;
use ::repo_state::git_common_dir;
use ::shared::git::default_vcs;
use ::watch_sync::WatchSyncError;

pub(super) fn seed_now(shared: &ServiceShared, job: &QueuedJob) -> Result<bool, WatchSyncError> {
    let folder = job.folder.as_deref();
    let cancel = shared.lock().cancellations.get(&job.id).cloned();
    let check = || {
        if cancel.as_ref().is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Acquire)) {
            return Err(SeedError::Io("the seed was stopped".into()));
        }
        Ok(())
    };
    let key = HoldKey { root: job.root.clone(), folder: job.folder.clone() };
    let on_writer = || clear_layer_failure(shared, &key);
    seed_and_register(
        shared,
        job,
        |source, target, store| seed_until_cancelled(target, source, store, folder, &check, &on_writer),
        |target, options| {
            let discard = |root: &std::path::Path| discard_replaced_index(root, folder);
            register_project_with(&shared.options.state_dir, target, options, &discard).map(|_| ())
        },
        |target| git_common_dir(&default_vcs(), target),
    )
}
