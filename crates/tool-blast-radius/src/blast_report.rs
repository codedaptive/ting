//! `BlastReport`: what a diff's changed lines reach in the graph.

use super::{Area, Impacted, Module, OutsideFocus, Seed};
use tool_support::queries_shared::ChangedFile;

/// The blast radius of a diff: its changed files, the seeds they hold, the dependents the walk reached, and those
/// grouped into modules and areas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlastReport {
    /// The label of the range the diff was read from.
    pub basis: String,
    /// The walk's depth limit; `None` for the full closure.
    pub depth: Option<u32>,
    /// The files the diff changed.
    pub changed: Vec<ChangedFile>,
    /// Changed files the index does not hold.
    pub unindexed: Vec<String>,
    /// Files the diff deleted.
    pub deleted: Vec<String>,
    /// The changed nodes the walk starts from.
    pub seeds: Vec<Seed>,
    /// The dependents the walk reached.
    pub impacted: Vec<Impacted>,
    /// The dependents outside the changed files, grouped by directory, without the test-only modules; under a
    /// focus, only those inside it.
    pub modules: Vec<Module>,
    /// The modules whose dependents are all in test files.
    pub test_modules: Vec<Module>,
    /// The changed files grouped by directory, with their test signal.
    pub areas: Vec<Area>,
    /// True when the report was computed with `strict`.
    pub strict: bool,
    /// Set only for a call from a session that has a focus: the dependents outside it. `impacted`,
    /// `test_modules`, `areas`, `seeds` and `changed` are not split.
    pub outside_focus: Option<OutsideFocus>,
}
