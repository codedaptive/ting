use super::StatusLineageGraph;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLineageStep {
    pub branch: String,
    pub parent: Option<String>,
    pub scope_digest: String,
    pub newest: Option<StatusLineageGraph>,
    pub in_progress: Option<StatusLineageGraph>,
    pub pinned: Option<StatusLineageGraph>,
}
