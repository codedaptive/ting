use super::hold_key::HoldKey;
use super::service_state::ServiceState;

pub(super) fn queue_places_due(state: &mut ServiceState) -> Vec<(u64, u32)> {
    let mut due = Vec::new();
    state.queue_places.retain(|job, _| state.progress_requests.contains_key(job));
    for (job, requests) in &state.progress_requests {
        if state.queue.find_queued(|queued| queued.id == *job).is_some_and(|queued| {
            state.rebuild_keys.contains(&HoldKey { root: queued.root.clone(), folder: queued.folder.clone() })
        }) {
            state.queue_places.remove(job);
            continue;
        }
        let Some(ahead) = state.queue.jobs_ahead(job) else {
            state.queue_places.remove(job);
            continue;
        };
        if state.queue_places.get(job) != Some(&ahead) {
            state.queue_places.insert(job.clone(), ahead);
            due.extend(requests.iter().map(|&request| (request, ahead)));
        }
    }
    due
}
