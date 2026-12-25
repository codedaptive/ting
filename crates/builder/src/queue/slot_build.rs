use super::{JobKind, Lane, QueuedJob, Runner};

pub(super) fn slot_build(job: &QueuedJob, runner: &Runner) -> bool {
    job.kind == JobKind::BuildRootGraph || (runner.lane == Lane::Base && job.kind.is_cold())
}
