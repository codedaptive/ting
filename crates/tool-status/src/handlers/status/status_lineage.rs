use super::StatusLineageStep;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum StatusLineage {
    #[default]
    NotRead,
    Read(Vec<StatusLineageStep>),
}
