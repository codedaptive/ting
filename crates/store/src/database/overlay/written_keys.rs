use std::collections::HashSet;

use crate::database::keys::{EdgeKey, ReferenceKey};

#[derive(Default)]
pub(super) struct WrittenKeys {
    pub(super) edge_keys: HashSet<EdgeKey>,
    pub(super) reference_keys: HashSet<ReferenceKey>,
    pub(super) from_node_ids: HashSet<String>,
    pub(super) removed_rows: HashSet<i64>,
    pub(super) gave_up: bool,
}
