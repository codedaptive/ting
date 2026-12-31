use std::collections::BTreeSet;

use crate::database::keys::ReferenceKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetryableCandidate {
    pub row_id: i64,
    pub key: ReferenceKey,
    pub name_tail: String,
    pub member_tail: String,
    pub module_parked: bool,
    pub matched: BTreeSet<String>,
}
