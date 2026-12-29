use std::collections::HashSet;
use std::path::{Path, PathBuf, MAIN_SEPARATOR};

use crate::{root_top_of, RootTop, Vcs};
use ::vcs::{VcsError, WorkTreeState};

pub fn read_left_out_paths(vcs: &dyn Vcs, root: &Path) -> Option<HashSet<String>> {
    let (top, prefix) = match root_top_of(vcs, root) {
        RootTop::Under { top, prefix } => (top, prefix),
        RootTop::Held => return Some(HashSet::new()),
        RootTop::Unknown => return None,
    };
    let dirty: HashSet<PathBuf> = match crate::sparse_checkout_on(vcs, root) {
        Ok(true) => vcs.dirty_paths(root).ok()?.into_iter().map(PathBuf::from).collect(),
        Ok(false) | Err(VcsError::NotAWorkingCopy) => HashSet::new(),
        Err(_) => return None,
    };
    let mut left_out = HashSet::new();
    for entry in vcs.tracked_entries(root).ok()? {
        let Ok(path) = entry.path.strip_prefix(&prefix) else {
            continue;
        };
        let excluded = entry.state == WorkTreeState::LeftOut
            || (entry.state == WorkTreeState::CheckedOut
                && dirty.contains(path)
                && vcs
                    .sparse_leaves_out(&top, &entry.path.to_string_lossy().replace(MAIN_SEPARATOR, "/"))
                    .ok()?);
        if excluded {
            left_out.insert(path.to_string_lossy().replace(MAIN_SEPARATOR, "/"));
        }
    }
    Some(left_out)
}
