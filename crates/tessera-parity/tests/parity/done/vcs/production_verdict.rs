//! The decision for one production site of Done 9 (a).

/// What judge_production_site decided for a production site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProductionVerdict {
    /// A name test on a path: listed, not judged; carries the index of its `name-filter` row.
    NameFilter(usize),
    /// A failure: the rule's text.
    Failure { reason: &'static str },
}
