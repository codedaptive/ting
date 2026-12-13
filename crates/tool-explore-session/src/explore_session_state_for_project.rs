//! Read a detached copy of a project's full retained window.
use crate::{explore_project_key, ExploreProjectState, ExploreSessionState};
impl ExploreSessionState {
    pub fn for_project(&self, root: &str) -> Option<ExploreProjectState> {
        let key = explore_project_key(root)?;
        self.projects.iter().find(|(k, _)| k == &key).map(|(_, s)| s.clone())
    }
}
