use super::job_deadline_limit::JobDeadline;
use crate::JobKind;

pub(super) struct JobClock {
    pub(super) kind: JobKind,
    pub(super) root: String,
    pub(super) started_ms: u64,
    pub(super) deadline: JobDeadline,
    pub(super) stopped_ms: Option<u64>,
    pub(super) ended: bool,
    pub(super) stop: Option<String>,
}
