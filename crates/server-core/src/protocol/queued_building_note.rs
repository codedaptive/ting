use super::building_note::building_note;
use super::QueuedPlace;
use std::path::Path;

pub fn queued_building_note(root: &Path, place: &QueuedPlace) -> String {
    let QueuedPlace { jobs_ahead, cold_builds_ahead } = *place;
    let jobs = if jobs_ahead == 1 { "job waits" } else { "jobs wait" };
    let prefix = format!("{} Its build is queued: {jobs_ahead} {jobs} ahead of it", building_note(root));
    if cold_builds_ahead == 0 {
        return format!("{prefix}.");
    }
    let builds = if cold_builds_ahead == 1 { "cold build waits" } else { "cold builds wait" };
    format!("{prefix}, and {cold_builds_ahead} {builds} for a build slot ahead of it.")
}
