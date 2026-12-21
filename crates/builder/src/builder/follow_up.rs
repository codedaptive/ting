use std::time::Instant;

use super::await_asked_job::await_asked_job;
use super::await_registered_job::await_registered_job;
use super::hold_key::HoldKey;
use super::job_outcome::JobOutcome;
use super::queue_catch_up::queue_catch_up;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use crate::JobKind;
use ::watch_sync::WatchSyncError;

#[derive(Clone)]
pub(super) enum FollowUp {
    Sync,
    CatchUp,
    WatchSync(Vec<String>),
}

impl FollowUp {
    pub(super) fn enqueue(&self, state: &mut ServiceState, key: &HoldKey) -> Result<String, WatchSyncError> {
        let (kind, paths): (_, &[String]) = match self {
            Self::Sync => (JobKind::Sync, &[]),
            Self::CatchUp => return queue_catch_up(state, key),
            Self::WatchSync(paths) => (JobKind::WatchSync, paths),
        };
        state.queue.enqueue(kind, &key.root, key.folder.as_deref(), paths)
            .map_err(|error| WatchSyncError::Failed(error.to_string()))
    }

    pub(super) fn wait<'a>(
        &self,
        shared: &'a ServiceShared,
        mut state: StateGuard<'a>,
        key: &HoldKey,
        queued: Option<String>,
        deadline: Option<Instant>,
        abandon: &dyn Fn(&ServiceState) -> Option<String>,
    ) -> Result<(StateGuard<'a>, JobOutcome), WatchSyncError> {
        if let Some(id) = queued {
            state.queue.ask_job(&id);
            return Ok(await_registered_job(shared, state, &id, deadline, abandon));
        }
        let id = self.enqueue(&mut state, key)?;
        shared.notify();
        Ok(await_asked_job(shared, state, &id, deadline, abandon))
    }
}
