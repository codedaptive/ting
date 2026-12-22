use crate::database::keys::ReferenceKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetryableCandidate {
    pub row_id: i64,
    pub key: ReferenceKey,
    pub file_path: Option<String>,
    pub name_tail: String,
    pub member_tail: String,
    pub module_parked: bool,
}
