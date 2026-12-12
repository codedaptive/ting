use super::{BuildSize, QueuedJob, Runner};

impl Runner {
    pub fn of(job: &QueuedJob) -> Runner {
        if job.kind.is_maintenance() || (job.kind.is_cold() && job.size == BuildSize::Large) {
            Runner::Main
        } else {
            Runner::Second
        }
    }
}
