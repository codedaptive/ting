use builder_folder::index_folder;
use builder_holds::{
    await_work_under_way, detach_progress_request, queued_job, HoldKey, ServiceShared, ServiceState, UnderWayEnd,
};
use builder_protocol::InitAnswer;
use std::path::Path;
use std::sync::MutexGuard;
use store_location::is_initialized_in;
use watch_sync_errors::WatchSyncError;

/// Waits, the lock released meanwhile, for the work under way on `key` (`await_work_under_way`): the `Seed` or
/// `ColdBuild` job of `key` to its end, or, while `key` is in `building` with no such job (an index being closed,
/// removed or discarded, or an `init` readying it, before its build is queued), the next announcement. Then
/// `AlreadyInitialized` when `root` has an index, else `Failed` with the job's message or "the build under way ended
/// with no index"; a stop meanwhile is `Failed`. The last waiter of an explicit build drops the result its own waiter
/// did not take. When the job under way as the wait starts is an explicit build (`attach_to_explicit_build`),
/// `request` is attached to its progress from then on, with no replay of the reports before, and detached
/// (`detach_progress_request`) as the wait ends, however it ends; a seed or `ensure`'s cold build pushes none.
pub(crate) fn await_init(
    shared: &ServiceShared,
    mut state: MutexGuard<'_, ServiceState>,
    root: &Path,
    key: HoldKey,
    request: u64,
) -> Result<InitAnswer<resolve_store_results::StoreResolution>, WatchSyncError> {
    let attached = attach_to_explicit_build(&mut state, &key, request);
    let detach = |state: &mut ServiceState| {
        if let Some(job) = &attached {
            detach_progress_request(state, job, request);
        }
    };
    let failure = match await_work_under_way(shared, state, &key) {
        UnderWayEnd::JobEnded { mut state, id, outcome } => {
            detach(&mut state);
            if !state.waiters.contains_key(&id) {
                state.builds.remove(&id);
            }
            outcome.err().map(|e| e.message().to_string())
        }
        UnderWayEnd::NothingQueued => {
            detach(&mut shared.lock());
            None
        }
        UnderWayEnd::Stopping => {
            detach(&mut shared.lock());
            return Err(WatchSyncError::Failed("the index builder is stopping".into()));
        }
    };
    if init_initialized(root, &key) {
        return Ok(InitAnswer::AlreadyInitialized { root: key.root });
    }
    Err(WatchSyncError::Failed(failure.unwrap_or_else(|| "the build under way ended with no index".into())))
}

/// Attaches `request` to the progress of the job under way on `key` (`queued_job`) when that job is an explicit build
/// (it has an entry in `progress_requests`), answering the job's id; `None`, with nothing attached, otherwise.
fn attach_to_explicit_build(state: &mut ServiceState, key: &HoldKey, request: u64) -> Option<String> {
    let id = queued_job(state, key)?;
    state.progress_requests.get_mut(&id)?.push(request);
    Some(id)
}

/// Whether `root` has an index in `key`'s folder (`is_initialized_in`).
pub(crate) fn init_initialized(root: &Path, key: &HoldKey) -> bool {
    is_initialized_in(root, index_folder(key.folder.as_deref()).as_deref())
}
