use std::collections::HashMap;

use super::slot_build::slot_build;
use super::{QueuedJob, Runner};

pub(crate) fn cold_builds_ahead(waiting: &[QueuedJob], runners: &HashMap<String, Runner>, id: &str) -> Option<u32> {
    let index = waiting.iter().position(|job| job.id == id)?;
    let Some(runner) = runners.get(id).filter(|runner| slot_build(&waiting[index], runner)) else {
        return Some(0);
    };
    let count = waiting[..index]
        .iter()
        .filter(|job| runners.get(&job.id).is_some_and(|other| other != runner && slot_build(job, other)))
        .count();
    Some(u32::try_from(count).unwrap_or(u32::MAX))
}
