//! `OrphansOutput`: the report with the range it was read from, as the renderers take it.

use super::OrphansReport;
use store::LayerState;
use tool_support::completeness::Completeness;

/// The fork's `OrphansOutput` (render.ts), with the report's completeness, the index states it was read from and
/// the listed files that differ on disk.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OrphansOutput {
    /// `<base>...HEAD`, or `<base>...HEAD plus uncommitted changes` (merge base to the working tree).
    pub basis: String,
    /// The full merge-base commit sha.
    pub merge_base: String,
    pub report: OrphansReport,
    /// Whether the report may be missing edges, and why (SPEC-codegraph-server rules 45-46).
    pub completeness: Completeness,
    /// The state of each index layer the report was read from, top layer first (SPEC-codegraph-server rule 53);
    /// empty when not known, and then rendered as nothing.
    pub index_state: Vec<LayerState>,
    /// The project-relative paths of the listed files that differ on disk from the index (SPEC-codegraph-server rule
    /// 53), rendered in full as `Stale:` lines (text) or `staleFiles` (JSON); empty when none or not known, and then
    /// rendered as nothing.
    pub stale_files: Vec<String>,
}
