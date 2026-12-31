use std::collections::{BTreeSet, HashSet};

#[derive(Default)]
pub(super) struct PrunedScope {
    pub(super) named: BTreeSet<String>,
    pub(super) unnamed: HashSet<(String, usize)>,
}
