use super::exit_idle::EXIT_IDLE;
use super::exit_job_deadline::EXIT_JOB_DEADLINE;

pub(super) fn ordinary_exit(code: Option<i32>) -> bool {
    matches!(code, Some(EXIT_IDLE | EXIT_JOB_DEADLINE))
}
