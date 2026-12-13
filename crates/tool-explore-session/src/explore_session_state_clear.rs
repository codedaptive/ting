//! Forget one session's history.
use crate::ExploreSessionState;
impl ExploreSessionState {
    pub fn clear(&mut self) {
        self.projects.clear();
    }
}
