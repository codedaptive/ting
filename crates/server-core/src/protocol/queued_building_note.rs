use super::building_note::building_note;
use std::path::Path;

pub fn queued_building_note(root: &Path, jobs_ahead: u32) -> String {
    let jobs = if jobs_ahead == 1 { "job waits" } else { "jobs wait" };
    format!("{} Its build is queued: {jobs_ahead} {jobs} ahead of it.", building_note(root))
}
