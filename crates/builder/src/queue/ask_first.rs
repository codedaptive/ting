use std::collections::{HashMap, HashSet};

use super::{GraphKey, QueuedJob};

pub(super) fn ask_first(
    waiting: &mut [QueuedJob],
    asked: &mut HashSet<String>,
    queued_at: &HashMap<String, (i64, i32)>,
    bases: &HashMap<String, String>,
    graph_needs: &HashMap<String, GraphKey>,
    wanted: impl Fn(&QueuedJob) -> bool,
) {
    asked.retain(|id| waiting.iter().any(|job| &job.id == id));
    asked.extend(waiting.iter().filter(|job| wanted(job)).map(|job| job.id.clone()));
    loop {
        let awaited: Vec<String> = waiting
            .iter()
            .filter(|job| !asked.contains(&job.id) && awaited_by_asked(job, waiting, asked, bases, graph_needs))
            .map(|job| job.id.clone())
            .collect();
        if awaited.is_empty() {
            break;
        }
        asked.extend(awaited);
    }
    if waiting.iter().any(|job| asked.contains(&job.id)) {
        waiting.sort_by_key(|job| (!asked.contains(&job.id), queued_at.get(&job.id).copied().unwrap_or((i64::MAX, 0))));
    }
}

fn awaited_by_asked(
    job: &QueuedJob,
    waiting: &[QueuedJob],
    asked: &HashSet<String>,
    bases: &HashMap<String, String>,
    graph_needs: &HashMap<String, GraphKey>,
) -> bool {
    if let Some(target) = &job.graph {
        let key = target.key();
        return asked.iter().any(|id| graph_needs.get(id) == Some(&key));
    }
    waiting.iter().any(|layer| {
        asked.contains(&layer.id) && layer.folder == job.folder && bases.get(&layer.id) == Some(&job.root)
    })
}
