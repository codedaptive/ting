use super::{file_matches_row, PathChecks};
use tool_protocol::ProjectHandle;
use crate::lookup::is_line_only_language;
use tool_support_hits::GrepError;
use tool_support_hits::RawHit;
use std::collections::HashSet;

/// Port of grep-core.ts `checkPaths`: one row lookup and freshness check per distinct retained path.
pub(crate) fn check_paths(
    project: &dyn ProjectHandle,
    kept: &[RawHit],
) -> Result<PathChecks, GrepError> {
    let mut seen = HashSet::new();
    let mut checks = PathChecks::default();
    for hit in kept {
        if !seen.insert(&hit.path) {
            continue;
        }
        let row = project.graph()
            .file_by_path(&hit.path)
            .map_err(|error| GrepError::Failed(error.to_string()))?;
        let same = match row {
            Some(row) => {
                if is_line_only_language(row.language) {
                    checks.line_only.insert(hit.path.clone());
                }
                file_matches_row(project.sources(), &project.root().join(&hit.path), &row).unwrap_or(false)
            }
            None => false,
        };
        if !same {
            checks.changed.insert(hit.path.clone());
        }
    }
    Ok(checks)
}
