//! Detached state in least-recently-recorded order.
use crate::{ExploreProjectState, ExploreSessionState};
impl ExploreSessionState {
    pub fn snapshot(&self) -> Vec<ExploreProjectState> {
        self.projects.iter().map(|(_, s)| s.clone()).collect()
    }
}
