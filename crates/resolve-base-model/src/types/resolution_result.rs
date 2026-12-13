//! `ResolutionResult`: what a resolution run returns.

use super::{ResolvedRef, UnresolvedRef};
use std::collections::BTreeMap;

/// The outcome of resolving a batch of references.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResolutionResult {
    /// References linked to a target.
    pub resolved: Vec<ResolvedRef>,
    /// References that could not be resolved.
    pub unresolved: Vec<UnresolvedRef>,
    /// The counts.
    pub stats: ResolutionStats,
}

/// Counts of one resolution run. `by_method` is keyed by `ResolvedBy::as_str`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResolutionStats {
    pub total: usize,
    pub resolved: usize,
    pub unresolved: usize,
    pub by_method: BTreeMap<String, usize>,
}
