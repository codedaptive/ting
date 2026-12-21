use super::service_state::ServiceState;
use super::status_view::StatusView;

impl StatusView {
    pub(super) fn new(state: &ServiceState) -> Self {
        Self {
            queue: state.queue.status(),
            cancellations: state.cancellations.clone(),
            failures: state.layer_failures.clone(),
            waits: state.holds.iter().filter_map(|(key, hold)| {
                hold.waits_for.as_ref().map(|message| (key.clone(), message.clone()))
            }).collect(),
            owed: state.layer_builds_owed.clone(),
            rebuild_jobs: state.rebuild_jobs.clone(),
        }
    }
}
