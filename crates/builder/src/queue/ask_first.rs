use std::collections::{HashMap, HashSet};

use super::QueuedJob;

pub(super) fn ask_first(
    waiting: &mut [QueuedJob],
    asked: &mut HashSet<String>,
    queued_at: &HashMap<String, (i64, i32)>,
    bases: &HashMap<String, String>,
    wanted: impl Fn(&QueuedJob) -> bool,
) {
    asked.retain(|id| waiting.iter().any(|job| &job.id == id));
    asked.extend(waiting.iter().filter(|job| wanted(job)).map(|job| job.id.clone()));
    if asked.is_empty() {
        return;
    }
    let stamp = |job: &QueuedJob| queued_at.get(&job.id).copied().unwrap_or((i64::MAX, 0));
    loop {
        let awaited: Vec<String> = waiting
            .iter()
            .filter(|job| !asked.contains(&job.id) && awaited_by_asked(job, waiting, asked, bases, stamp))
            .map(|job| job.id.clone())
            .collect();
        if awaited.is_empty() {
            break;
        }
        asked.extend(awaited);
    }
    waiting.sort_by_key(|job| (!asked.contains(&job.id), stamp(job)));
}

fn awaited_by_asked(
    job: &QueuedJob,
    waiting: &[QueuedJob],
    asked: &HashSet<String>,
    bases: &HashMap<String, String>,
    stamp: impl Fn(&QueuedJob) -> (i64, i32),
) -> bool {
    waiting.iter().any(|other| {
        asked.contains(&other.id)
            && ((other.root == job.root && stamp(job) < stamp(other))
                || (other.folder == job.folder && bases.get(&other.id) == Some(&job.root)))
    })
}
