use std::collections::HashSet;
use std::path::{Path, PathBuf, MAIN_SEPARATOR};

use crate::{root_prefix, Vcs};
use ::vcs::WorkTreeState;

pub fn left_out_paths(vcs: &dyn Vcs, root: &Path) -> HashSet<String> {
    let Some((top, prefix)) = root_prefix(vcs, root) else {
        return HashSet::new();
    };
    let dirty: HashSet<PathBuf> = if matches!(vcs.is_sparse(root), Ok(true)) {
        vcs.dirty_paths(root).unwrap_or_default().into_iter().map(PathBuf::from).collect()
    } else {
        HashSet::new()
    };
    vcs.tracked_entries(root)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entry| {
            let path = entry.path.strip_prefix(&prefix).ok()?;
            let excluded = entry.state == WorkTreeState::LeftOut
                || (entry.state == WorkTreeState::CheckedOut
                    && dirty.contains(path)
                    && vcs.sparse_leaves_out(&top, &entry.path.to_string_lossy().replace(MAIN_SEPARATOR, "/"))
                        .unwrap_or(false));
            excluded.then(|| path.to_string_lossy().replace(MAIN_SEPARATOR, "/"))
        })
        .collect()
}
