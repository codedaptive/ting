use super::{Lane, QueuedJob, Runner};

pub(super) fn slot_build(job: &QueuedJob, runner: &Runner) -> bool {
    runner.lane == Lane::Base && job.kind.is_cold()
}
