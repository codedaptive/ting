use crate::seed_worktree::initialized;
use builder_holds::{await_work_under_way, HoldKey, ServiceShared, ServiceState, UnderWayEnd};
use builder_protocol::SeedOutcome;
use std::path::Path;
use std::sync::MutexGuard;

/// Waits, the lock released meanwhile, for the work under way on `key` (`await_work_under_way`) and answers by the job
/// queued for it. A job of `key` that was waited for to its end: `AlreadyIndexed` when `root` then has an index, else
/// `Failed` with the job's message (or that it ended with no index); `builds` is left as it is, for an explicit build's
/// own waiter. Once `key` is not building and nothing is queued: `AlreadyIndexed` when `root` has an index, else
/// `Failed` saying nothing was queued. A stop meanwhile is `Failed`.
pub(crate) fn await_seed(
    shared: &ServiceShared,
    state: MutexGuard<'_, ServiceState>,
    root: &Path,
    key: HoldKey,
) -> SeedOutcome {
    let folder = key.folder.clone();
    let folder = folder.as_deref();
    match await_work_under_way(shared, state, &key) {
        UnderWayEnd::JobEnded { state, outcome, .. } => {
            drop(state);
            match outcome {
                _ if initialized(root, folder) => SeedOutcome::AlreadyIndexed { root: key.root },
                Err(e) => SeedOutcome::Failed { message: e.message().to_string() },
                Ok(_) => {
                    SeedOutcome::Failed { message: format!("the seed or build of {} ended with no index", key.root) }
                }
            }
        }
        UnderWayEnd::NothingQueued if initialized(root, folder) => SeedOutcome::AlreadyIndexed { root: key.root },
        UnderWayEnd::NothingQueued => SeedOutcome::Failed {
            message: format!("no seed or build of {} was queued after the work under way", key.root),
        },
        UnderWayEnd::Stopping => SeedOutcome::Failed { message: "the index builder is stopping".into() },
    }
}
