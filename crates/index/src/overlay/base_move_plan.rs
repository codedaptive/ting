use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct BaseMovePlan {
    pub base_changed: BTreeSet<String>,
    pub reread: Vec<String>,
    pub returning: Vec<String>,
}
