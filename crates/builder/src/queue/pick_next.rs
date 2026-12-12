use super::lease_priority::lease_priority;
use super::{QueuedJob, Runner};

fn overlaps(a: &QueuedJob, b: &QueuedJob) -> bool {
    a.folder == b.folder
        && std::iter::once(&a.root)
            .chain(&a.also_roots)
            .any(|root| root == &b.root || b.also_roots.contains(root))
}

pub(super) fn pick_next(
    waiting: &[QueuedJob],
    running: &[QueuedJob],
    runner: Runner,
    now_ms: u64,
) -> Option<usize> {
    let ready = |job: &QueuedJob| job.not_before_ms <= now_ms;
    let (index, job) = waiting
        .iter()
        .enumerate()
        .filter(|(_, job)| Runner::of(job) == runner && ready(job))
        .filter(|(_, job)| !running.iter().any(|active| overlaps(job, active)))
        .min_by_key(|(_, job)| lease_priority(job))?;
    if job.kind.is_maintenance()
        && running.iter().chain(waiting.iter().filter(|job| ready(job))).any(|other| !other.kind.is_maintenance())
    {
        return None;
    }
    Some(index)
}
