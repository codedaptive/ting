use std::collections::HashMap;

use super::cold_builds_ahead::cold_builds_ahead;
use super::{QueuedJob, Runner};

pub(crate) fn jobs_ahead(waiting: &[QueuedJob], runners: &HashMap<String, Runner>, id: &str) -> Option<u32> {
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
    let on_builder = u32::try_from(on_builder).unwrap_or(u32::MAX);
    Some(on_builder.saturating_add(cold_builds_ahead(waiting, runners, id).unwrap_or(0)))
}
