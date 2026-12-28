use super::status_lineage_graph::StatusLineageGraph;
use super::status_lineage_pin::StatusLineagePin;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLineageStep {
    pub branch: String,
    pub newest: Option<StatusLineageGraph>,
    pub in_progress: Option<StatusLineageGraph>,
    pub pinned: Option<StatusLineagePin>,
}
