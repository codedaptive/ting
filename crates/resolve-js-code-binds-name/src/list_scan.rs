//! `ListScan`: what the parameter-list walks from the `(` of one text share (`list_match_end.rs`).

use std::collections::HashSet;

/// For one text only: the heads from which no walk reaches a match end, and the `group_ends` tables of its `{}` and
/// `[]` groups, built by the first walk that needs them. A fresh scan per `(` gives the same ends as one shared
/// scan; sharing it walks a head that reaches no end once per text, while a head that reaches one is not kept and is
/// walked again by each walk that comes to it.
#[derive(Default)]
pub(crate) struct ListScan {
    pub(crate) failed: HashSet<usize>,
    pub(crate) braces: Option<Vec<Option<usize>>>,
    pub(crate) brackets: Option<Vec<Option<usize>>>,
}
