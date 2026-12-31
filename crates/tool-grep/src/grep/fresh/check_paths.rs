use super::{file_matches_row, PathChecks};
use crate::grep::lookup::is_line_only_language;
use ::store::Store;
use ::tool_support::text_search::GrepError;
use ::tool_support::text_search::RawHit;
use std::collections::HashSet;
use std::path::Path;

pub(crate) fn check_paths(
    store: &Store,
    source: &dyn ::shared::FileSource,
    root: &Path,
    kept: &[RawHit],
    held: &dyn Fn(&str) -> bool,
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
        if row
            .as_ref()
            .is_some_and(|row| is_line_only_language(row.language))
        {
            checks.line_only.insert(hit.path.clone());
        }
        if !held(&hit.path) {
            continue;
        }
        if !row.is_some_and(|row| {
            file_matches_row(source, &root.join(&hit.path), &row).unwrap_or(false)
        }) {
            checks.changed.insert(hit.path.clone());
        }
    }
    Ok(checks)
}
