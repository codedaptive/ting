use super::status_lineage_step::StatusLineageStep;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusLineage {
    NotRead,
    Read(Vec<StatusLineageStep>),
}
