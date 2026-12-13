//! `OrphanedByStep`: what one orphaned-by step found for a set (server spec rule 61).
//!
//! A plain data type, so it has no test; `find_orphaned_by_tests.rs` checks the values `find_orphaned_by` gives it.

use tool_orphans_model::OrphanNode;

/// The symbols the set would leave unreached, in no promised order, or why the text-mention search could not run.
/// When `not_run` holds a reason, `orphaned` is empty: no symbol is called orphaned without that search (the tools
/// lane's pick where rule 61 is silent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrphanedByStep {
    /// The orphaned symbols.
    pub orphaned: Vec<OrphanNode>,
    /// Why the text-mention search could not run, as `run_orphans` words it; `None` when it ran.
    pub not_run: Option<String>,
}
