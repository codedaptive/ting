//! `ReplacementReport`: what other files' edges into a re-extracted file became.

/// The counts of `prepare_replacement` for one file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct ReplacementReport {
    /// Other files' edges moved onto the nodes that replace their targets.
    pub(super) edges_reattached: usize,
    /// Other files' edges turned back into pending references.
    pub(super) references_resurrected: usize,
}
