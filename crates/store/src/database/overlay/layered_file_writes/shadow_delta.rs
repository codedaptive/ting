use std::collections::BTreeSet;

use super::super::reference_copies::ReferenceCopies;

#[derive(Default)]
pub(super) struct ShadowDelta {
    pub(super) tables: BTreeSet<String>,
    pub(super) nodes_changed: bool,
    pub(super) in_place: Option<(Vec<i64>, Option<ReferenceCopies>)>,
}
