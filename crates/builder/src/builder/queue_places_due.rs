use super::service_state::ServiceState;

pub(super) fn queue_places_due(state: &mut ServiceState) -> Vec<(u64, u32)> {
    let mut due = Vec::new();
    state.queue_places.retain(|job, _| state.progress_requests.contains_key(job));
    let pending = state.queue.unclassified();
    for (job, requests) in &state.progress_requests {
        if pending.iter().any(|(id, _, _, _)| id == job) {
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
