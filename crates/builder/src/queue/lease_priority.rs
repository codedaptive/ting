use super::QueuedJob;

pub(super) fn lease_priority(job: &QueuedJob) -> (bool, bool) {
    (job.kind.is_maintenance(), job.kind.is_cold())
}
