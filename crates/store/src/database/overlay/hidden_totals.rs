use std::collections::BTreeMap;

use ::shared::{EdgeKind, Language, NodeKind};

#[derive(Default, Clone, PartialEq, Debug)]
pub(in crate::database) struct HiddenTotals {
    pub nodes: BTreeMap<NodeKind, i64>,
    pub edges: BTreeMap<EdgeKind, i64>,
    pub files: BTreeMap<Language, i64>,
    pub parsed_files: BTreeMap<Language, i64>,
    pub parsed: BTreeMap<Language, i64>,
    pub pending: i64,
}
