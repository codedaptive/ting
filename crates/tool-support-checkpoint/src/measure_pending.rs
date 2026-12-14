//! Measure changed source files against a completed index.
use graph_api::{IndexCompletion, ProjectGraph};
use repo_state_freshness::count_changes_since_index;
use source_api::SourceSettings;
use std::path::Path;

/// Count added, changed and removed paths with the settings from this project's source tree.
/// An incomplete or unrecorded index and a failed read all give an unknown count.
pub fn measure_pending(root: &Path, graph: &dyn ProjectGraph, sources: &dyn SourceSettings) -> Option<usize> {
    if graph.completion().ok()? != IndexCompletion::Complete {
        return None;
    }
    let counts = count_changes_since_index(root, graph, &sources.load_scan_config(root)).ok()?;
    Some(counts.added + counts.modified + counts.removed)
}
