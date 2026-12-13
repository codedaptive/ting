use std::collections::BTreeSet;
use std::collections::HashMap;

pub(in super::super) struct GlobCaptures {
    pub(in super::super) slots: BTreeSet<usize>,
    pub(in super::super) names: HashMap<Vec<u16>, Vec<(usize, usize)>>,
    pub(in super::super) valid: bool,
}
