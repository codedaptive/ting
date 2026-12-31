use super::{QueuedJob, MAINTENANCE_ROOT};

pub(super) fn maintenance_blocked(
    index: usize,
    waiting: &[QueuedJob],
    running: &[QueuedJob],
    now_ms: u64,
) -> bool {
    let global = waiting[index].root == MAINTENANCE_ROOT;
    running.iter().any(|job| global || job.kind.is_maintenance())
        || waiting.iter().enumerate().any(|(position, job)| {
            job.not_before_ms <= now_ms
                && if job.kind.is_maintenance() { position < index } else { global }
        })
}
