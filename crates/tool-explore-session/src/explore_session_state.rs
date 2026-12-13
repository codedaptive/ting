//! One MCP session's history; no project-global or static storage.
use crate::ExploreProjectState;
#[derive(Default)]
pub struct ExploreSessionState {
    /// Least recently recorded project first. Reads do not change recency.
    pub(super) projects: Vec<(String, ExploreProjectState)>,
}
