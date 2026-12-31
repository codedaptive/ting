use std::collections::HashMap;

use super::cold_builds_ahead::cold_builds_ahead;
use super::slot_build::slot_build;
use super::{QueuedJob, Runner};

pub(crate) fn jobs_ahead(
    waiting: &[QueuedJob],
    running: &[QueuedJob],
    runners: &HashMap<String, Runner>,
    layer_jobs: usize,
    id: &str,
) -> Option<u32> {
    let (index, target) = waiting.iter().enumerate().find(|(_, job)| job.id == id)?;
    let Some(runner) = runners.get(id) else {
        let count = waiting[..index].iter().filter(|job| job.root == target.root && job.folder == target.folder).count();
        return Some(u32::try_from(count).unwrap_or(u32::MAX));
    };
    let position = (target.kind.is_maintenance(), index);
    let on_builder = waiting
        .iter()
        .enumerate()
        .filter(|(i, job)| runners.get(&job.id) == Some(runner) && (job.kind.is_maintenance(), *i) < position)
        .count();
    let target_uses_slot = slot_build(target, runner);
    let ahead = waiting[..index]
        .iter()
        .filter(|job| {
            runners.get(&job.id).is_some_and(|other| {
                other.repo == runner.repo && other != runner && !(target_uses_slot && slot_build(job, other))
            })
        })
        .count();
    let busy = running.iter().filter_map(|job| runners.get(&job.id)).filter(|r| r.repo == runner.repo).count();
    let other = ahead.min((busy + ahead).saturating_sub(layer_jobs.saturating_sub(1)));
    let place = u32::try_from(on_builder + other).unwrap_or(u32::MAX);
    Some(place.saturating_add(cold_builds_ahead(waiting, runners, id).unwrap_or(0)))
}
