use super::CompletenessReason;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Completeness {
    pub reasons: Vec<CompletenessReason>,
    pub data_files: usize,
}
