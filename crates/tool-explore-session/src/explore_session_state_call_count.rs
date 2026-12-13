//! The lifetime call count, including evicted detail.
use crate::ExploreSessionState;
impl ExploreSessionState {
    pub fn call_count(&self, root: &str) -> u64 {
        self.for_project(root).map_or(0, |p| p.call_count)
    }
}
