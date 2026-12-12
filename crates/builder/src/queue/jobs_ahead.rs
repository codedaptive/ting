use super::lease_priority::lease_priority;
use super::{QueuedJob, Runner};

pub(super) fn jobs_ahead(waiting: &[QueuedJob], running: &[QueuedJob], id: &str) -> Option<u32> {
    let (index, target) = waiting.iter().enumerate().find(|(_, job)| job.id == id)?;
    let runner = Runner::of(target);
    let position = (lease_priority(target), index);
    let active = running.iter().filter(|job| Runner::of(job) == runner).count();
    let earlier = waiting
        .iter()
        .enumerate()
        .filter(|(i, job)| Runner::of(job) == runner && (lease_priority(job), *i) < position)
        .count();
    Some(u32::try_from(active + earlier).unwrap_or(u32::MAX))
}
