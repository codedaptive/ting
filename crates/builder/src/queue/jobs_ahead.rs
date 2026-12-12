use super::QueuedJob;

pub(super) fn jobs_ahead(running: Option<&QueuedJob>, waiting: &[QueuedJob], id: &str) -> Option<u32> {
    let order = |(position, job): (usize, &QueuedJob)| {
        (job.kind.is_maintenance(), job.kind.is_cold(), position)
    };
    let target = order(waiting.iter().enumerate().find(|(_, job)| job.id == id)?);
    let ahead = waiting.iter().enumerate().map(order).filter(|key| *key < target).count();
    Some(u32::try_from(ahead).unwrap_or(u32::MAX).saturating_add(u32::from(running.is_some())))
}
