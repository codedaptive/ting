use crate::is_canonical_indexed_path;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::searchable_paths_result::SearchablePathsResult;

/// Port of grep-core.ts `searchablePaths`: only canonical paths to regular files inside the real root.
pub(crate) fn searchable_paths(root: &Path, files: &[String]) -> SearchablePathsResult {
    let mut real_root = None;
    let mut folders = HashMap::<PathBuf, bool>::new();
    let mut paths = Vec::new();
    let mut skipped = 0;
    for rel in files {
        if !is_canonical_indexed_path(rel) {
            skipped += 1;
            continue;
        }
        let absolute = root.join(rel);
        let Ok(metadata) = std::fs::symlink_metadata(&absolute) else {
            skipped += 1;
            continue;
        };
        let mut inside = |path: &Path| {
            real_root
                .get_or_insert_with(|| root.canonicalize().ok())
                .as_ref()
                .is_some_and(|root| path.starts_with(root))
        };
        let allowed = if metadata.is_file() {
            let folder = absolute.parent().unwrap_or(root);
            folder == root
                || *folders
                    .entry(folder.to_path_buf())
                    .or_insert_with(|| folder.canonicalize().is_ok_and(|real| inside(&real)))
        } else if metadata.is_symlink() {
            absolute
                .canonicalize()
                .is_ok_and(|real| inside(&real) && std::fs::metadata(real).is_ok_and(|m| m.is_file()))
        } else {
            false
        };
        if allowed {
            paths.push(rel.clone());
        } else {
            skipped += 1;
        }
    }
    SearchablePathsResult { paths, skipped }
}
