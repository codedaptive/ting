use super::{file_matches_row, PathChecks};
use graph_api::IndexRead;
use crate::lookup::is_line_only_language;
use ::tool_support::text_search::GrepError;
use ::tool_support::text_search::RawHit;
use std::collections::HashSet;
use std::path::Path;

/// Port of grep-core.ts `checkPaths`: one row lookup and freshness check per distinct retained path.
pub(crate) fn check_paths(
    store: &dyn IndexRead,
    root: &Path,
    kept: &[RawHit],
) -> Result<PathChecks, GrepError> {
    let mut seen = HashSet::new();
    let mut checks = PathChecks::default();
    for hit in kept {
        if !seen.insert(&hit.path) {
            continue;
        }
        let row = store
            .file_by_path(&hit.path)
            .map_err(|error| GrepError::Failed(error.to_string()))?;
        let same = match row {
            Some(row) => {
                if is_line_only_language(row.language) {
                    checks.line_only.insert(hit.path.clone());
                }
                file_matches_row(&root.join(&hit.path), &row).unwrap_or(false)
            }
            None => false,
        };
        if !same {
            checks.changed.insert(hit.path.clone());
        }
    }
    Ok(checks)
}
