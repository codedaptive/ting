use super::job_outcome::JobOutcome;
use super::state_guard::StateGuard;

pub(super) enum UnderWayEnd<'a> {
    JobEnded { state: StateGuard<'a>, id: String, outcome: JobOutcome },
    NothingQueued,
    Stopping,
}
