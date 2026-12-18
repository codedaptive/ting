use super::service_state::ServiceState;
use ::index::IndexResult;

impl ServiceState {
    pub(super) fn take_build(&mut self, id: &str) -> Option<IndexResult> {
        if self.waiters.contains_key(id) {
            self.builds.get(id).cloned()
        } else {
            self.builds.remove(id)
        }
    }
}
