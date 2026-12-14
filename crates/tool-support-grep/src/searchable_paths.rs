use crate::{is_canonical_indexed_path, searchable_paths_result::SearchablePathsResult};
use tool_protocol::ProjectHandle;

/// Keep regular files inside the project, checking both the indexed name and link target.
pub(crate) fn searchable_paths(project: &dyn ProjectHandle, files: &[String]) -> SearchablePathsResult {
    let sources = project.sources();
    let paths: Vec<_> = files.iter().filter(|rel| {
        is_canonical_indexed_path(rel) && sources.path_within_root(project.root(), rel)
            .is_some_and(|path| sources.stat(&path).is_ok())
    }).cloned().collect();
    SearchablePathsResult { skipped: files.len() - paths.len(), paths }
}
