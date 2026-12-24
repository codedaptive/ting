use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use crate::{JobKind, QueuedJob};

pub(super) fn sync_work_queued(state: &ServiceState, key: &HoldKey, running: bool) -> bool {
    let syncs = |job: &QueuedJob| {
        !state.cancelled(&job.id)
            && job.root == key.root
            && job.folder == key.folder
            && matches!(job.kind, JobKind::CatchUp | JobKind::Sync | JobKind::WatchSync)
    };
    if running {
        state.queue.find_queued(syncs).is_some()
    } else {
        state.queue.find_waiting(syncs).is_some()
    }
}
