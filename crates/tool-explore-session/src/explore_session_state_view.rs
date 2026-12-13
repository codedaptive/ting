//! Bound the history copied into one call without resetting counters.
use crate::{ExploreSessionState, ExploreSessionView, EXPLORE_SESSION_LIMITS};
impl ExploreSessionState {
    pub fn view(&self) -> ExploreSessionView {
        let mut projects = self.snapshot();
        for p in &mut projects {
            let discard = p.calls.len().saturating_sub(EXPLORE_SESSION_LIMITS[4]);
            p.calls.drain(..discard);
        }
        ExploreSessionView { projects }
    }
}
