use std::collections::HashMap;

use super::slot_build::slot_build;
use super::{QueuedJob, Runner};

pub(super) fn jobs_ahead(waiting: &[QueuedJob], runners: &HashMap<String, Runner>, id: &str) -> Option<u32> {
    let (index, target) = waiting.iter().enumerate().find(|(_, job)| job.id == id)?;
    let Some(runner) = runners.get(id) else {
        let count = waiting[..index].iter().filter(|job| job.root == target.root).count();
        return Some(u32::try_from(count).unwrap_or(u32::MAX));
    };
    let position = (target.kind.is_maintenance(), index);
    let earlier = waiting.iter().enumerate().filter(|(i, job)| {
        let Some(other) = runners.get(&job.id) else { return false };
        if other == runner {
            (job.kind.is_maintenance(), *i) < position
        } else {
            *i < index && slot_build(target, runner) && slot_build(job, other)
        }
    }).count();
    Some(u32::try_from(earlier).unwrap_or(u32::MAX))
}
