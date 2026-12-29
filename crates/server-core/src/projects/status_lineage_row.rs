use super::StatusLineageRowGraph;

#[derive(Debug, Clone, PartialEq)]
pub struct StatusLineageRow {
    pub branch: Option<String>,
    pub parent: Option<String>,
    pub scope_digest: Option<String>,
    pub newest: Option<StatusLineageRowGraph>,
    pub in_progress: Option<StatusLineageRowGraph>,
    pub pinned: Option<StatusLineageRowGraph>,
}
