use std::collections::{HashMap, HashSet};

use super::{GraphKey, QueuedJob};

pub(super) fn ask_first(
    waiting: &mut [QueuedJob],
    asked: &mut HashSet<String>,
    queued_at: &HashMap<String, (i64, i32)>,
    graph_needs: &HashMap<String, GraphKey>,
    wanted: impl Fn(&QueuedJob) -> bool,
) {
    asked.retain(|id| waiting.iter().any(|job| &job.id == id));
    asked.extend(waiting.iter().filter(|job| wanted(job)).map(|job| job.id.clone()));
    let needed: Vec<String> = waiting
        .iter()
        .filter(|job| needed_by_asked(job, asked, graph_needs))
        .map(|job| job.id.clone())
        .collect();
    asked.extend(needed);
    if waiting.iter().any(|job| asked.contains(&job.id)) {
        waiting.sort_by_key(|job| (!asked.contains(&job.id), queued_at.get(&job.id).copied().unwrap_or((i64::MAX, 0))));
    }
}

fn needed_by_asked(job: &QueuedJob, asked: &HashSet<String>, graph_needs: &HashMap<String, GraphKey>) -> bool {
    job.graph.as_ref().is_some_and(|target| {
        let key = target.key();
        asked.iter().any(|id| graph_needs.get(id) == Some(&key))
    })
}
