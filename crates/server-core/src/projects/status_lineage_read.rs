use super::StatusLineageRow;

#[derive(Debug, Clone, PartialEq)]
pub enum StatusLineageRead {
    NotRead,
    Read(Vec<StatusLineageRow>),
}
