use super::is_canonical_indexed_path;
use ::shared::{EntryKind, FileSource};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::searchable_paths_result::SearchablePathsResult;

pub(crate) fn searchable_paths(files: &dyn FileSource, root: &Path, rels: &[String]) -> SearchablePathsResult {
    let mut real_root = None;
    let mut folders = HashMap::<PathBuf, bool>::new();
    let mut paths = Vec::new();
    let mut skipped = 0;
    for rel in rels {
        if !is_canonical_indexed_path(rel) {
            skipped += 1;
            continue;
        }
        let absolute = root.join(rel);
        let Ok(metadata) = files.symlink_metadata(&absolute) else {
            skipped += 1;
            continue;
        };
        let mut inside = |path: &Path| {
            real_root
                .get_or_insert_with(|| files.canonicalize(root).ok())
                .as_ref()
                .is_some_and(|root| path.starts_with(root))
        };
        let allowed = match metadata.kind {
            EntryKind::File => {
                let folder = absolute.parent().unwrap_or(root);
                folder == root
                    || *folders
                        .entry(folder.to_path_buf())
                        .or_insert_with(|| files.canonicalize(folder).is_ok_and(|real| inside(&real)))
            }
            EntryKind::Symlink => files.canonicalize(&absolute).is_ok_and(|real| {
                inside(&real) && files.metadata(&real).is_ok_and(|m| m.kind == EntryKind::File)
            }),
            EntryKind::Directory | EntryKind::Other => false,
        };
        if allowed {
            paths.push(rel.clone());
        } else {
            skipped += 1;
        }
    }
    SearchablePathsResult { paths, skipped }
}
