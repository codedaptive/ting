use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct ShadowDelta {
    pub(super) tables: BTreeSet<String>,
    pub(super) nodes_changed: bool,
    pub(super) in_place_removed: Option<Vec<i64>>,
}
