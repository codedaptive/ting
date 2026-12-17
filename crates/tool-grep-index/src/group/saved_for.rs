use graph_api::IndexRead;
use graph_data::GraphError;
use crate::result::GrepGroup;
use crate::result::GrepSaved;
use std::collections::HashSet;

/// Port of grep-core.ts `savedFor`: sum indexed sizes once per retained path with a row.
pub fn saved_for(store: &dyn IndexRead, groups: &[GrepGroup]) -> Result<Option<GrepSaved>, GraphError> {
    let mut seen = HashSet::new();
    let mut saved = GrepSaved {
        files: 0,
        baseline_chars: 0,
    };
    for group in groups {
        if !seen.insert(&group.path) {
            continue;
        }
        if let Some(row) = store.file_by_path(&group.path)? {
            saved.files += 1;
            saved.baseline_chars += row.size;
        }
    }
    Ok((saved.files > 0).then_some(saved))
}
